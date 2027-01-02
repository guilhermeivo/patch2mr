#!/usr/bin/env bash
set -euo pipefail

gitlab_url="https://gitlab.com"
project_path=""
namespace=""
presigned_url=""
file_path=""
args=()

error() {
    echo "Error: $1" >&2
    exit 1
}

usage() {
    cat <<EOF
Usage: $0 --path PROJECT_PATH (--presigned-url URL | --file TAR_GZ) [OPTIONS]

Options:
  --path PATH             Name/slug of the new GitLab project (required)
  --namespace NAMESPACE   Target group or username path (optional)
  --presigned-url URL     Remote URL for GitLab.com (/projects/remote-import)
  --file FILE             Local .tar.gz path for Self-Managed (/projects/import)
  --gitlab-url URL        GitLab base URL (default: https://gitlab.com)
  --help                  Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
    if [[ "$1" == --*=* ]]; then
        set -- "${1%%=*}" "${1#*=}" "${@:2}"
    fi

    case "$1" in
        --help)
            usage
            exit 0
        ;;
        --gitlab-url)
            [[ $# -lt 2 ]] && error "--gitlab-url requires an argument."
            gitlab_url="${2%/}"
            shift 2
        ;;
        --path)
            [[ $# -lt 2 ]] && error "--path requires an argument."
            project_path="$2"
            shift 2
        ;;
        --namespace)
            [[ $# -lt 2 ]] && error "--namespace requires an argument."
            namespace="$2"
            shift 2
        ;;
        --presigned-url|--url)
            [[ $# -lt 2 ]] && error "$1 requires an argument."
            presigned_url="${2//\\/}"
            shift 2
        ;;
        --file)
            [[ $# -lt 2 ]] && error "--file requires an argument."
            file_path="$2"
            shift 2
        ;;
        *)
            error "Invalid option: $1"
        ;;
    esac
done

[[ -z "$project_path" ]] && error "--path argument is required."
[[ -z "$presigned_url" && -z "$file_path" ]] && error "Provide either --presigned-url or --file."
[[ -n "$presigned_url" && -n "$file_path" ]] && error "Use only one of --presigned-url or --file."

if [[ -n "$file_path" && ! -f "$file_path" ]]; then
    error "File not found: $file_path"
fi

presigned_url="${presigned_url//\\/}"

if [[ -z "${GITLAB_TOKEN:-}" ]]; then
    read -rsp "GITLAB_TOKEN: " GITLAB_TOKEN
    echo "" >&2
    [[ -z "$GITLAB_TOKEN" ]] && error "GITLAB_TOKEN cannot be empty."
    export GITLAB_TOKEN
fi

api_base="${gitlab_url}/api/v4"

if [[ -n "$presigned_url" ]]; then
    # https://docs.gitlab.com/api/project_import_export/#import-a-project-from-a-remote-archive
    payload=$(jq -n \
        --arg url "$presigned_url" \
        --arg path "$project_path" \
        --arg namespace_path "$namespace" \
        '{url: $url, path: $path, namespace_path: $namespace_path}')

    echo "Starting remote import to ${api_base}/projects/remote-import..."

    response=$(curl -i --request POST \
        --header "PRIVATE-TOKEN: $GITLAB_TOKEN" \
        --header "Content-Type: application/json" \
        --data "$payload" \
        "${api_base}/projects/remote-import")
else
    echo "Uploading ${file_path} to ${api_base}/projects/import..."

    # https://docs.gitlab.com/api/project_import_export/#import-a-project-from-a-local-archive
    form_args=(
        --form "path=${project_path}"
        --form "file=@${file_path}"
    )
    [[ -n "$namespace" ]] && form_args+=(--form "namespace=${namespace}")

    response=$(curl --silent --show-error --fail-with-body \
        --request POST \
        --header "PRIVATE-TOKEN: $GITLAB_TOKEN" \
        "${form_args[@]}" \
        "${api_base}/projects/import")
fi

project_id=$(echo "$response" | jq -r '.id // empty')
[[ -z "$project_id" ]] && error "Unexpected API response: $response"

echo "Import scheduled for project ID: $project_id"

while true; do
    status_json=$(curl --silent --show-error --fail-with-body \
        --header "PRIVATE-TOKEN: $GITLAB_TOKEN" \
        "${api_base}/projects/${project_id}/import")

    status=$(echo "$status_json" | jq -r '.import_status')
    echo "$(date +%H:%M:%S) - Status: $status"

    case "$status" in
        finished)
            echo "Import completed successfully!"
            break
            ;;
        failed)
            import_error=$(echo "$status_json" | jq -r '.import_error // "Unknown error"')
            error "Import failed: $import_error"
            ;;
        scheduled|started|none)
            sleep 10
            ;;
        *)
            error "Unexpected import status: $status"
            ;;
    esac
done

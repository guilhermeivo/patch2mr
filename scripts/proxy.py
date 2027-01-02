#!/usr/bin/env python3

import argparse
import os
import urllib.error
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import boto3

FORWARD_HEADERS = (
    "content-length",
    "content-type",
    "etag",
    "last-modified",
    "accept-ranges",
)


def generate_urls(bucket, key):
    endpoint = os.getenv("S3_ENDPOINT", "http://localhost:9000")
    expires = int(os.getenv("PRESIGN_EXPIRES", "7200"))

    s3 = boto3.client(
        "s3",
        endpoint_url=endpoint,
        aws_access_key_id=os.getenv("AWS_ACCESS_KEY_ID", "admin"),
        aws_secret_access_key=os.environ["SECRET_KEY"],
        region_name=os.getenv("AWS_DEFAULT_REGION", "us-east-1"),
    )

    params = {
        "Bucket": bucket,
        "Key": key,
    }

    head_url = s3.generate_presigned_url(
        "head_object",
        Params=params,
        ExpiresIn=expires,
    )

    get_url = s3.generate_presigned_url(
        "get_object",
        Params=params,
        ExpiresIn=expires,
    )

    return head_url, get_url


def make_handler(head_url, get_url):
    class S3PresignedProxy(BaseHTTPRequestHandler):
        def _proxy(self, method, target_url, send_body):
            req = urllib.request.Request(target_url, method=method)

            try:
                with urllib.request.urlopen(req) as resp:
                    self.send_response(resp.status)

                    for key, value in resp.headers.items():
                        if key.lower() in FORWARD_HEADERS:
                            self.send_header(key, value)

                    self.end_headers()

                    if send_body:
                        while chunk := resp.read(1024 * 1024):
                            self.wfile.write(chunk)

            except urllib.error.HTTPError as err:
                self.send_response(err.code)
                self.end_headers()

            except urllib.error.URLError as err:
                print(f"Error accessing S3: {err}", flush=True)
                self.send_error(502, "Error accessing S3")

        def do_HEAD(self):
            self._proxy("HEAD", head_url, send_body=False)

        def do_GET(self):
            self._proxy("GET", get_url, send_body=True)

    return S3PresignedProxy


def main():
    parser = argparse.ArgumentParser(description="HTTP proxy for S3/RustFS files.")

    parser.add_argument(
        "--port",
        type=int,
        default=int(os.getenv("PROXY_PORT", "8081")),
    )

    parser.add_argument(
        "--file",
        type=int,
        default=int(os.getenv("S3_KEY", "gitlab.tar.gz")),
    )

    parser.add_argument(
        "--bucket",
        type=int,
        default=int(os.getenv("S3_BUCKET", "gitlab-import")),
    )

    args = parser.parse_args()

    print("Generating pre-signed URLs...", flush=True)

    head_url, get_url = generate_urls(args.bucket, args.file)

    print("URLs successfully generated.", flush=True)

    handler = make_handler(head_url, get_url)

    server = ThreadingHTTPServer(
        ("0.0.0.0", args.port),
        handler,
    )

    print(
        f"S3 proxy running at http://0.0.0.0:{args.port}",
        flush=True,
    )

    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nClosing proxy...", flush=True)
        server.server_close()


if __name__ == "__main__":
    main()

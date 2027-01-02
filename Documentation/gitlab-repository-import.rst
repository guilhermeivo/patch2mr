GitLab repository import
========================

Using GitLab Self-Managed [#f1]_
--------------------------------

Start the local GitLab instance (already configured with a 10 GB upload limit):

.. code-block:: bash

    SECRET_KEY='password' docker compose \
        -f infra/docker-compose.yml up -d

Since there is no 5 GB limit from the Cloudflare proxy, there is no need to use
an S3 bucket or a tunnel; simply import the tarball directly via the API
(:code:`/api/v4/projects/import`) or through a Rake task inside the container.

.. code-block:: bash

    ./scripts/import.sh \
        --gitlab-url="http://localhost:8080" \
        --path="what-if-the-linux-used-mr" \
        --file="dist/gitlab.tar.gz"

Without using GitLab Self-Managed
---------------------------------

Since the final tarball required to import the project into GitLab exceeds 5 GB,
which is the maximum limit supported by the Cloudflare proxy in front of GitLab,
it is necessary to use an object storage solution (bucket) that provides a
:code:`GET` presigned URL. For a self-hosted alternative, we can run an official
RustFS container [#rustfs]_:

.. code-block:: bash

    SECRET_KEY='password' docker compose \
        -f infra/docker-compose.yml \
        --profile s3 up -d rustfs

.. note::

    Keep in mind that before starting the import, GitLab checks the file size
    using the :code:`HEAD` method, so the URL must be available for both
    :code:`GET` and :code:`HEAD` via a proxy.

.. code-block:: bash

    SECRET_KEY='password' python3 scripts/proxy.py

Next, to make the presigned URL externally accessible to GitLab, we can expose
the RustFS API port (9000) via a tunnel [#cloudflared]_:

.. code-block:: bash

    cloudflared tunnel --url http://localhost:9000

or, if you are using the proxy,

.. code-block:: bash

    cloudflared tunnel --url http://localhost:8081

.. warning::

    Managed services with a free tier usually require registering a credit card
    and do not block usage once the free limit is reached; any excess
    consumption is automatically billed to your invoice.

Once the tarball upload to object storage is complete, you need to access the
GitLab API to import the repository

.. code-block:: bash

    ./scripts/import.sh \
        --path="what-if-the-linux-used-mr" \
        --namespace="username" \
        --presigned-url='https://....trycloudflare.com'

.. [#f1] Install GitLab in a Docker container <https://docs.gitlab.com/install/docker/installation/>
.. [#rustfs] RustFS <https://rustfs.com/>
.. [#cloudflared] Cloudflare Tunnel client <https://github.com/cloudflare/cloudflared>

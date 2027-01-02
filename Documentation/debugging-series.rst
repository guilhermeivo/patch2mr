Debugging patch series in Git
=============================

Inspecting series references and commits [#git-log]_
----------------------------------------------------

List all stored references belonging to a specific series by its
:code:`message_key` using :code:`git for-each-ref` [#git-for-each-ref]_:

.. code-block:: bash

    git for-each-ref "refs/series/<message_key>/*"

To inspect a specific commit and view all matching references attached to it,
use :code:`--decorate=full`:

.. code-block:: bash

    git log <tip> --oneline --decorate=full --decorate-refs="refs/*"

Comparing series revisions
--------------------------

Use :code:`git range-diff` [#git-range-diff]_ to inspect changes between two
iterations of a series (e.g., :code:`v1` vs :code:`v2`):

.. code-block:: bash

    git range-diff <base>..<v1-tip> <base>..<v2-tip>

.. [#git-log] git-log Documentation <https://git-scm.com>
.. [#git-for-each-ref] git-for-each-ref Documentation <https://git-scm.com>

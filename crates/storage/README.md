# forest-storage

Adapters for version records, generated artifacts, snapshots, and resource blobs
belong here. The scaffold only defines stored artifact metadata.

Start with SQLite and a local blob directory when persistence is implemented.
World-node adapters may later use PostgreSQL and S3-compatible object storage.
Storage references must be resolved by an adapter; they are not arbitrary local
paths supplied to the filesystem. No database or persistence adapter exists yet.

# forest-world

World snapshots, ownership, publishing rules, dependency tracking, and generation
scheduling belong here. The initial scaffold defines dependency metadata only.

Future commits must validate authorship and space usage. Reading another object's
geometry never grants write access. The first dependency scheduler should reject
cycles and retain revision references for reproducible generation.

`Follow` expresses the author's intent; this enum does not implement automatic
regeneration, authorization, or cycle detection.

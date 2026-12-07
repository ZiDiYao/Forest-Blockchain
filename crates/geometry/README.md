# forest-geometry

Renderer-independent geometry construction and read-only spatial queries belong
here. The initial scaffold provides finite, validated axis-aligned bounds.

Mesh generators, ray casts, nearest-surface queries, and spatial indexing are
future work. This crate must not decide who owns geometry or where publishing is
allowed; those are world rules.

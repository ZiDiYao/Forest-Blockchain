# Tree around a house

Planned interaction example: author B reads the geometry of author A's house at
a specified revision and generates a tree around it. The tree owns its own
geometry and cannot mutate the house. A dependency update rebuilds the tree only
under its author's selected update policy.

The scenario must inspect geometry rather than depend on a built-in house/tree
interaction. No runnable example is included until world queries and dependency
tracking are implemented.

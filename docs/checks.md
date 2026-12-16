# Compare · v0.2.1

Select two entries by file order. A is the baseline. Positive change means B is larger, which can be undesirable for costs or latency. Percentages use the absolute baseline. N/A indicates an undefined result. Bookmarks last until the workspace resets.

    repolens-cli --compare examples/studio.lock 1 2
    repolens-cli --compare examples/studio.lock 1 2 1 100

The optional final pair sets a ceiling on B. Invalid or missing metrics and exceeded ceilings exit unsuccessfully. CSV uses full file order for IDs. Run cargo test --locked compare::checks to reproduce the numbered checks. The values below are for entry A of the small fixture embedded in src/compare.rs.

Only resolved edges count. Distances use breadth-first search. The subtree includes the selected package. Indirect counts exclude direct links.

| ID | Capability | Expected A |
|---:|---|---:|
| 1 | Indirect only | 2 |
| 2 | Deepest shortest path | 3 |
| 3 | Mean dependency hops | 1.6 |
| 4 | Peak layer width | 3 |
| 5 | Subgraph edges | 7 |
| 6 | Extra edges beyond tree | 2 |
| 7 | Reachable leaves | 2 |
| 8 | Branching dependencies | 1 |
| 9 | Largest child fanout | 2 |
| 10 | Dependency coverage % | 62.5 |
| 11 | Direct leaves | 1 |
| 12 | Exclusive direct imports | 1 |
| 13 | Shared inside subtree | 1 |
| 14 | Imported from outside | 1 |
| 15 | Outside import edges | 1 |
| 16 | Private dependencies | 4 |
| 17 | Also imported transitively | 1 |
| 18 | Distinct crate names | 6 |
| 19 | Extra version slots | 0 |
| 20 | Most versions per name | 1 |
| 21 | Indirect consumers only | 1 |
| 22 | Affected roots | 1 |
| 23 | Farthest consumer hops | 2 |
| 24 | Consumer coverage % | 25 |
| 25 | Single-import consumers | 0 |
| 26 | Cycle peers | 0 |
| 27 | Self references | 0 |
| 28 | Weak component size | 8 |
| 29 | Disconnected packages | 1 |
| 30 | Sibling branches outside reach | 0 |
| 31 | Compare two entries | See assertion |
| 32 | Swap baseline and candidate | See assertion |
| 33 | Multi-word search | See assertion |
| 34 | Exclude multiple keywords | See assertion |
| 35 | Category isolation | See assertion |
| 36 | Differences only | See assertion |
| 37 | Increase detection | See assertion |
| 38 | Decrease detection | See assertion |
| 39 | Undefined input audit | See assertion |
| 40 | Minimum relative change | See assertion |
| 41 | Alphabetic index | See assertion |
| 42 | Rank by absolute relative change | See assertion |
| 43 | Top N report | See assertion |
| 44 | Metric bookmarks | See assertion |
| 45 | Focus on bookmarked measures | See assertion |
| 46 | Reset filters preserving selection | See assertion |
| 47 | CSV report with escaped names | See assertion |
| 48 | Markdown comparison table | See assertion |
| 49 | CLI file comparison | See assertion |
| 50 | CI absolute ceiling by metric number | See assertion |


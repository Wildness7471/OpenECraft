# Editing speed

The speed budgets that CI enforces and how the canvas meets them.

| Budget (CI benchmark at 1,000 and 5,000 pages) | Target |
| --- | --- |
| Frame while panning or dragging; own edit visible | < 16 ms |
| Visible page and open reports up to date | < 100 ms |
| Open a project / switch page | < 1 s / < 50 ms |
| Page with 100,000 entities / 3D enclosure with 2,000 parts | 60 fps |
| Hit test or snap | < 1 ms |
| Edit affecting 10,000 block properties: visible page up to date | < 100 ms |
| Edit on a 2,000-page project: visible page and its checks up to date (a full analysis took 6.1 to 6.3 s on 2026-12-03, [storage.md](storage.md#speed-of-the-storage-layer)) | < 100 ms |

Analysis is the largest cost: a full analysis grows faster than the project (4 times the pages took about 10 times
as long), so incremental analysis (2.4) and analysis on worker threads (1.3) come before any other speed work.

How the canvas meets them, as in a CAD program:

- A retained GPU scene with instanced symbols and a glyph atlas, so a frame redraws only what changed.
- An R-tree per page for selection and object snaps: endpoint, midpoint, intersection, perpendicular, tangent and
  centre.
- Window and crossing selection, grips and dynamic input; a keyboard command line with aliases beside the ribbon.
- In 3D: picking through a bounding volume tree, culling, level of detail, instancing, section views and mates.

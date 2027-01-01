# Asset Manifest

Location: `%APPDATA%\NativePods\assets\models\<model_id>\`. Never committed to the repository.

| Slot | Format | Size | Required |
|---|---|---|---|
| `buds-pair.png` | transparent PNG | 1024 x 1024 | yes |
| `case-closed.png` | transparent PNG | 1024 x 1024 | yes |
| `bud-left.png`, `bud-right.png` | transparent PNG | 1024 x 1024 | optional |
| `case-open.png` | transparent PNG | 1024 x 1024 | optional |
| `popup-loop.webm` | VP9 with alpha, loop up to 6 s | 720 x 720 | optional |

Model IDs: `airpods-pro-2` (default), `airpods-pro-1`, `airpods-pro-3`, `airpods-4-anc`, `airpods-4`, `airpods-3`, `airpods-2`, `airpods-1`, `airpods-max`.

Reference pages (from the project brief, not yet checked):
- https://www.apple.com/airpods-pro/
- https://www.apple.com/airpods-4/
- https://www.apple.com/airpods-max/
- https://www.apple.com/airpods/compare/

Primary import path: drag and drop in Settings. `fetch-assets.ps1` will only include URLs that have been tested; none are verified yet.

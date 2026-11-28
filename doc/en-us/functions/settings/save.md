## Purpose
Save the file once, manually.

## Abbreviation
Shortcut `Ctrl + S` = `save`.

## Syntax
`save`

## Parameters
This function does **not** accept any parameters.

## Example
Input:
`save`

Effect:
Depending on the actual situation, outputs `Saved successfully.` and saves the file, or outputs a warning or an error.

## Warnings and Errors
### Warning

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Automatic saving is already on.` | `auto-save` is on in the settings, so saving manually has the same effect. | Check whether this is expected. |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `File lost.` | After the file was opened, it was moved or deleted. | Find where the file went and try to restore it to its original place, then run this function again. |

## Notes
None.


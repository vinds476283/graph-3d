## Purpose
Create a new file.

## Abbreviation
- Shortcut `Ctrl + N` = `new`

## Syntax
`new [mode]`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description                                     | Status  | Default |
| ---- | ---- | -------------------------------------- | --- | --------- |
| 1    | `u8` | Open mode: `0` opens the new file in a new window, `1` replaces the content of the current window. | Optional | `0` |

## Example
Input:
`new 1`

Effect:
Open a new file by replacing the content of the current window. If the content of the current window has not been saved, it first asks `The current file is not saved. Save it? (Y/n)`.

## Warnings and Errors

### Warning

None.

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Invalid parameter 1.` | Parameter 1 does not match the allowed values. | Check how parameter 1 is filled in. |

## Notes
None.

## Purpose
Undo a number of operations.

## Abbreviation
The shortcut `Ctrl + Z` = `undo`.

## Syntax
`undo [count]`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | `u128` | The number of steps to undo. | Optional | `1`   |

## Example
Input:
`undo 3`

Effect:
Undo three steps.

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Nothing was modified.` | The content is exactly the same before and after the modification. | Check whether this is expected. |
| `Undo zero steps?` | Parameter 1 is 0. | Check whether this is expected. |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Parameter 1 is invalid.` | The function in parameter 1 is not any existing function. | Check how parameter 1 is filled in. |
| `There are not enough previous operations to undo.` | The number of operations since this file was opened is smaller than the number of steps requested. | Check how parameter 1 is filled in. |

## Notes
None.

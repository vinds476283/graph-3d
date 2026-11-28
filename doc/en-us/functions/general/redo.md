## Purpose
Redo the operations that were just undone.

## Abbreviation
The shortcut `Ctrl + Y` = `redo`.

## Syntax
`redo [count]`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | `u128` | The number of steps to redo. | Optional | `1`   |

## Example
Input:
`redo 3`

Effect:
Redo the three steps that were just undone.

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Nothing was modified.` | The content is exactly the same before and after the modification. | Check whether this is expected. |
| `Redo zero steps?` | Parameter 1 is 0. | Check whether this is expected. |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Parameter 1 is invalid.` | The function in parameter 1 is not any existing function. | Check how parameter 1 is filled in. |
| `There are not enough previous undo operations to redo.` | The number of steps just undone is smaller than the number of steps requested. | Check how parameter 1 is filled in. |

## Notes
None.

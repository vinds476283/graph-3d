## Purpose
Set the style to light mode or dark mode.

## Abbreviation
None.

## Syntax
`style [switch]`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | `i8`  | Leave empty to view the current setting; `0` follows the system, `1` is light mode, `-1` is dark mode. | Optional | Leave empty to view the current setting. |

## Example
Input 1:
`style`

Effect 1:
Returns `style: -1`, `style: 0` or `style: 1` depending on the actual setting.

Input 2:
`style -1`

Effect 2:
Set to dark mode.

## Warnings and Errors
### Warning

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Same as the previous setting.` | The setting is already the same as the previous one. | Check whether this is expected. |

### Error

Always succeeds.

## Notes
None.


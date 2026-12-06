## Purpose
Turn automatic saving on or off.

## Abbreviation
None.

## Syntax
`auto-save [switch]`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | Boolean | Leave empty to view the current setting; `true` turns it on, `false` turns it off. | Optional | Leave empty to view the current setting. |

## Example
Input 1:
`auto-save`

Effect 1:
Returns `auto-save: true` or `auto-save: false` depending on the actual setting.

Input 2:
`auto-save true`

Effect 2:
Turn automatic saving on.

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


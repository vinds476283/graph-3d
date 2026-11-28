## Purpose
Turn automatic update checks on or off.

While this setting is on, `check-update` runs automatically once every time the software starts.

## Abbreviation
None.

## Syntax
`auto-check-update [switch]`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | Boolean | Leave empty to view the current setting; `true` turns it on, `false` turns it off. | Optional | Leave empty to view the current setting. |

## Example
Input 1:
`auto-check-update`

Effect 1:
Returns `auto-check-update: true` or `auto-check-update: false` depending on the actual setting.

Input 2:
`auto-check-update true`

Effect 2:
Turn automatic update checks on.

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


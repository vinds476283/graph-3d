## Purpose
Turn automatic updates on or off.

While this setting is on, `check-update` runs silently once every time the software starts, and the update is always confirmed.

## Abbreviation
None.

## Syntax
`auto-update [switch]`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | Boolean | Leave empty to view the current setting; `true` turns it on, `false` turns it off. | Optional | Leave empty to view the current setting. |

## Example
Input 1:
`auto-update`

Effect 1:
Returns `auto-update: true` or `auto-update: false` depending on the actual setting.

Input 2:
`auto-update true`

Effect 2:
Turn automatic update checks on.

## Warnings and Errors
### Warning

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Same as the previous setting.` | The setting is already the same as the previous one. | Check whether this is expected. |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `auto-check-update must be enabled first.` | Literally as it says. | Run `auto-check-update true` first, then run this command again. |

## Notes
None.


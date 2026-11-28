## Purpose
Turn the overload reminder on or off.

While this setting is off, if the computer takes more than 10 seconds and has not finished drawing, the program returns `This content is too complex. Continue drawing? (Y/n)`; the intended operation runs if and only if the answer is `Y`, and any other answer returns `Operation cancelled.` and nothing further is done.

If the operation continues and drawing is still not finished after another 10 seconds, the program returns `This function is too complex. Continue drawing? (Y/n/Yes and no longer remind)`; the intended operation runs if and only if the answer is `Y`, and the question is asked again every 10 seconds; the intended operation runs if and only if the answer is `Yes and no longer remind`, and the reminder is not shown again for this session.

While this setting is on, the reminder never appears.

## Abbreviation
None.

## Syntax
`never-remind [switch]`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | Boolean | Leave empty to view the current setting; `true` turns it on, `false` turns it off. | Optional | Leave empty to view the current setting. |

## Example
Input 1:
`never-remind`

Effect 1:
Returns `never-remind: true` or `never-remind: false` depending on the actual setting.

Input 2:
`auto-save true`

Effect 2:
Turn the overload reminder on.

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


## Purpose
Read all settings of this software on this computer.

## Abbreviation
None.

## Syntax
`setting [mode]`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | `i8` | Open mode: `0` opens the file `user_setting.json` with the default application, `1` reveals the file in its folder without opening it. | Optional | 0 |

## Example
Input:
`setting`

Effect:
Open the file `user_setting.json` with the default application.

## Warnings and Errors

### Warning

None.

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `File lost.` | The file `user_setting.json` has been moved or deleted. | Find where the file went and try to restore it to its original place, then run this function again. |


## Notes
None.


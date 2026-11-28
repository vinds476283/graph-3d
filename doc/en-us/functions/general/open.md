## Purpose
Open a file.

## Abbreviation
None.

## Syntax
`open <path> [open mode]`

## Parameters
This function takes 2 parameters:

| Parameter | Data type | Description                                     | Status  | Default       |
| ---- | ---- | -------------------------------------- | --- | --------- |
| 1    | string  | The path where the file is located. | Required  | Required parameters have no default. |
| 2    | `u8` | The open mode: `0` opens the file in a new window; `1` overwrites the content of the current window. | Optional  | `0`       |

## Example
Input:
`open C:\Users\vinds\Desktop\example.vinds3d 1`

Effect:
Open the file `example.vinds3d` by overwriting the current window. If the content of the current window has not been saved, the program first asks `The file in the current window has not been saved. Save it? (Y/n)`

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `The same file was opened.` | The file in the current window is the same as the new file. If parameter 2 is `0`, the computer opens a second copy normally; if it is `1`, nothing happens and there is no save prompt. | Check whether this is expected. |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Parameter 1 is invalid.` | The path is invalid or does not exist. | Check how parameter 1 is filled in. |
| `The file format is incorrect.` | The file extension is not `.vinds3d`. | Check how parameter 1 is filled in. |
| `The file is corrupted.` | The computer cannot parse the file. | Check the file, or contact technical support to repair it. |

## Notes
None.

## Purpose
Open the documentation.

## Abbreviation
- `doc` = `document`
- `?` = `document`

## Syntax
`document [documentation content] [open mode]`

## Parameters
This function takes 2 parameters:

| Parameter | Data type | Description                                     | Status  | Default       |
| ---- | ---- | -------------------------------------- | --- | --------- |
| 1    | string  | The documentation content. | Recommended  | `目录` |
| 2    | bool  | Open mode, `false` opens the documentation inside the software, `true` opens the online documentation. | Optional  | `false` |

## Example
Input 1:
`doc document`

Effect 1:
Open this document on this computer.

Input 2:
`? 标识名`

Effect 2:
Open [[identifier conventions|identifier conventions]] with the default opening method.

## Warnings and Errors

### Warning

None.

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `The documentation does not exist.` | The documentation does not exist. | Check how parameter 1 is filled in. |
| `Invalid parameter 2.` | Parameter 2 is not a boolean. | Check how parameter 2 is filled in. |

## Notes
None.

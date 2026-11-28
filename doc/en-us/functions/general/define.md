## Purpose
Define a user-defined function.

## Abbreviation
`def` = `define`

## Syntax
`def [definition mode] {|<name>} {|<function>}`

## Parameters
This function takes 3 parameters:

| Parameter | Data type | Description                                              | Status  | Default       |
| ---- | ---- | ----------------------------------------------- | --- | --------- |
| 1    | `i8` | The definition mode: `0` defines it only in this file; `1` makes the function available in any file on this computer. | Recommended  | `0`       |
| 2    | string  | The name of the defined function; see [[identifier conventions|identifier conventions]]. | Required | Required parameters have no default. |
| 3    | string  | The operation of the function. | Required  | Required parameters have no default. |

## Example
Input:
`def  {|s [x1] [y1] [name] [color]} {|segment [x1] [y1] [name] [color]}`

Effect:
Entering `s (0,1,2) A m #08f` has the same effect as `segment (0,1,2) A m #08f`.

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `The function has already been defined by <identifier>.` | The function is exactly the same as the one defined by `<identifier>`. | Check whether this is expected. |
| `This function is only defined in this file.` | Parameter 1 was not given, so the default value `0` was used. | Check whether this is expected. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 2.` | Required parameter 2 is not given. | Check how parameter 2 is filled in. |
| `Missing parameter 3.` | Required parameter 3 is not given. | Check how parameter 3 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not match the expected values. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 is invalid; see [[features|features]]. | Check how parameter 2 is filled in. |
| `Parameter 3 is invalid.` | The content of parameter 3 is invalid; see [[features|features]]. | Check how parameter 3 is filled in. |
| `The identifier is invalid.` | The identifier does not conform to [[identifier conventions|identifier conventions]]. | Check how parameter 2 is filled in. |

## Notes
None.

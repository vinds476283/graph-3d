## Purpose
Defines a variable.

## Abbreviation
- `v` = `variable`

## Syntax
`variable <number> <variable name>`

## Parameters
This function takes 2 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string | Name of the variable, see [[number conventions|number conventions]]. | Required | Required parameters have no default.   |
| 2    | string | Value of the variable, see [[identifier conventions|identifier conventions]]. | Required | Required parameters have no default.   |

## Example
Input:
`v a 12`

Effect:
Defines the variable $a=12$.

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This value has already been defined by <identifier>.` | This value is identical to the value of `<identifier>`. | Check whether this is intended.  |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Missing parameter 2.` | Required parameter 2 was not provided. | Check how parameter 2 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not match the [[number conventions|number conventions]]. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[identifier conventions|identifier conventions]].  | Check how parameter 2 is filled in.  |

## Notes
The content of a variable is stored as a string and is not precomputed.

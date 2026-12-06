## Purpose
Defines a range.

## Abbreviation
None.

## Syntax
`range <range> <name>`

## Parameters
This function takes 2 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | Range, see [[range conventions|range conventions]]. | Required  | Required parameters have no default.  |
| 2    | string  | Name of the range, see [[identifier conventions|identifier conventions]]. | Required | Required parameters have no default.  |

## Example
Input:
`range {|x>=2} a`

Effect:
Defines a range named $a$: $x\ge2$.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This range has already been defined by <identifier>.` | This range is identical to `<identifier>` except for its name. | Check whether this is intended.  |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Missing parameter 2.` | Required parameter 2 was not provided. | Check how parameter 2 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not match the [[range conventions|range conventions]].  | Check how parameter 1 is filled in.  |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[identifier conventions|identifier conventions]].  | Check how parameter 2 is filled in.  |

## Notes
The content of a range is stored as a string and is not precomputed.

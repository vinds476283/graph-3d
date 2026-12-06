## Purpose
Find the unit normal vector of a plane.

## Abbreviation
- `unv` = `unit-normal-vector`

## Syntax
`unit-normal-vector <plane> [name]`

## Parameters
This function takes 2 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The plane; see [[plane conventions|plane conventions]]. | Required  | Required parameters have no default. |
| 2    | string  | The name of the variable to be assigned; see [[identifier conventions|identifier conventions]]. | Optional  | Not assigned; printed directly. |

## Example
Input:
`S C x`

Effect:
Calculate a unit normal vector of plane $C$, then assign it to the vector $x$.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `The vector has already been defined by <identifier>.` | The vector is exactly the same as the value of `<identifier>`. | Check whether this is expected. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 is not given. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not conform to [[plane conventions|plane conventions]]. | Check how parameter 1 is filled in. |
| `The identifier is invalid.` | The last parameter does not conform to [[identifier conventions|identifier conventions]]. | Check how parameter 3 is filled in. |
| `The specified plane contains only one point.` | The plane in parameter 1 contains only one point. | Check how parameter 1 is filled in. |
| `The specified plane contains only one line.` | The plane in parameter 1 contains only one line. | Check how parameter 1 is filled in. |

## Notes
The vector is stored as a string, but it is precomputed before being stored.

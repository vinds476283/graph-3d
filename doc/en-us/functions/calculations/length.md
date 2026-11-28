## Purpose
Measure a length.

## Abbreviation
- `length p` = `length point`
- `length l` = `length line`

## Syntax
`length point <point 1> <point 2> [name]`
`length line <segment> [name]`

## Parameters
This function has several usage forms.

The first form takes 3 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The first point. | Required  | Required parameters have no default. |
| 2    | string  | The second point. | Required  | Required parameters have no default. |
| 3    | string  | The name of the variable to be assigned; see [[identifier conventions|identifier conventions]]. | Optional  | Not assigned; printed directly. |

The second form takes 2 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The segment. | Required  | Required parameters have no default. |
| 2    | string  | The name of the variable to be assigned; see [[identifier conventions|identifier conventions]]. | Optional  | Not assigned; printed directly. |

## Example
Input:
`length A B x`

Effect:
Calculate the length of segment $AB$, then assign it to $x$.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `The value has already been defined by <identifier>.` | The value is exactly the same as the value of `<identifier>`. | Check whether this is expected. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 is not given. | Check how parameter 1 is filled in. |
| `Missing parameter 2.` | The first form was used, but required parameter 2 is not given. | Check how parameter 2 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not conform to the corresponding conventions. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The first form was used, and the content of parameter 2 does not conform to the corresponding conventions. | Check how parameter 2 is filled in. |
| `The identifier is invalid.` | The last parameter does not conform to [[identifier conventions|identifier conventions]]. | Check how parameter 3 is filled in. |
| `The specified line is not a segment.` | The second form was used with an already defined line, but that line is not a segment. | Check how parameter 1 is filled in. |

## Notes
The value is stored as a string, but it is precomputed before being stored.

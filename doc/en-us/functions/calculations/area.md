## Purpose
Measure an area.

## Abbreviation
- `S` = `area`
- `area p` = `area point`
- `S p` = `area point`
- `area pl` = `area plane`
- `S pl` = `area plane`

## Syntax
`area point <point 1> <point 2> <point 3> [point 4] ... | [name]`
`area plane <plane> [name]`

## Parameters
This function has several usage forms.

The first form takes an arbitrary number of parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The first point. | Required  | Required parameters have no default. |
| 2    | string  | The second point. | Required  | Required parameters have no default. |
| 3    | string  | The third point. | Required  | Required parameters have no default. |
| 4,...    | string  | More points. | Optional  | Empty. |
| Pipe  | string  | If the last parameter needs to be given, this pipe symbol must be written. | Conditionally required | Empty. |
| Last  | string  | The name of the variable to be assigned; see [[identifier conventions|identifier conventions]]. | Optional  | Not assigned; printed directly. |

The second form takes 2 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The plane, which must be an already defined plane of finite size. | Required  | Required parameters have no default. |
| 2    | string  | The name of the variable to be assigned; see [[identifier conventions|identifier conventions]]. | Optional  | Not assigned; printed directly. |

## Example
Input:
`S A B C D | x`

Effect:
Calculate the area of the convex quadrilateral $ABCD$, then assign it to $x$.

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
| `Missing parameter 3.` | The first form was used, but required parameter 3 is not given. | Check how parameter 3 is filled in. |
| `Parameter 1 is invalid.` | The first form was used, and the content of parameter 1 does not conform to [[coordinate conventions|coordinate conventions]]. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The first form was used, and the content of parameter 2 does not conform to [[coordinate conventions|coordinate conventions]]. | Check how parameter 2 is filled in. |
| `Parameter $n$ is invalid.` | The first form was used, and the content of parameter $n$ does not conform to [[coordinate conventions|coordinate conventions]]. | Check how parameter $n$ is filled in. |
| `The identifier is invalid.` | The last parameter does not conform to [[identifier conventions|identifier conventions]]. | Check how parameter 3 is filled in. |
| `The specified points are not in the same plane.` | The first form was used, but the specified points are not in the same plane. | Check how parameters 1,2,3,... are filled in. |
| `The specified plane is infinite.` | The second form was used, but no value range was set for the plane, or the value range is infinite, resulting in an infinite area. | Check how parameter 1 is filled in. |

## Notes
The value is stored as a string, but it is precomputed before being stored.

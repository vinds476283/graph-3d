## Purpose
Measure an angle.

## Abbreviation
- `angle p` = `angle point`
- `angle l` = `angle line`
- `angle l-pl` = `angle line-plane`
- `angle pl` = `angle plane`

## Syntax
`angel point <center> <point 1> <point 2> [name]`: Measure the angle $\angle\text{点1 圆心 点2}$, taking the counterclockwise direction.
`angel line <line 1> <line 2> [name]`: Measure the angle between two lines.
`angel line-plane <line> <plane> [name]`: Measure the angle between a line and a plane.
`angel plane <plane 1> <plane 2> [name]`: Measure the dihedral angle.

## Parameters
This function has several usage forms.

The first form takes 4 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The point at the center of the angle. | Required  | Required parameters have no default. |
| 2    | string  | The first point. | Required  | Required parameters have no default. |
| 3    | string  | The second point. | Required  | Required parameters have no default. |
| 4    | string  | The name of the variable to be assigned; see [[identifier conventions|identifier conventions]]. | Optional  | Not assigned; printed directly. |

The second form takes 3 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The first line. | Required  | Required parameters have no default. |
| 2    | string  | The second line. | Required  | Required parameters have no default. |
| 3    | string  | The name of the variable to be assigned; see [[identifier conventions|identifier conventions]]. | Optional  | Not assigned; printed directly. |

The third form takes 3 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The line. | Required  | Required parameters have no default. |
| 2    | string  | The plane. | Required  | Required parameters have no default. |
| 3    | string  | The name of the variable to be assigned; see [[identifier conventions|identifier conventions]]. | Optional  | Not assigned; printed directly. |

The fourth form takes 3 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The first plane. | Required  | Required parameters have no default. |
| 2    | string  | The second plane. | Required  | Required parameters have no default. |
| 3    | string  | The name of the variable to be assigned; see [[identifier conventions|identifier conventions]]. | Optional  | Not assigned; printed directly. |

## Example
Input:
`angle l m x`

Effect:
Calculate the angle between line $l$ and line $m$, then assign it to $x$.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `The value has already been defined by <identifier>.` | The value is exactly the same as the value of `<identifier>`. | Check whether this is expected. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 is not given. | Check how parameter 1 is filled in. |
| `Missing parameter 2.` | Required parameter 2 is not given. | Check how parameter 2 is filled in. |
| `Missing parameter 3.` | The first form was used, but required parameter 3 is not given. | Check how parameter 3 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not conform to the corresponding conventions. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not conform to the corresponding conventions. | Check how parameter 2 is filled in. |
| `Parameter 3 is invalid.` | The first form was used, and the content of parameter 3 does not conform to the corresponding conventions. | Check how parameter 3 is filled in. |
| `The identifier is invalid.` | The last parameter does not conform to [[identifier conventions|identifier conventions]]. | Check how parameter 3 is filled in. |

## Notes
The value is stored as a string, but it is precomputed before being stored.

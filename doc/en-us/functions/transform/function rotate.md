## Purpose
Find the point obtained by rotating a point around another point by a given angle.

## Abbreviation
None.

## Syntax
`rotate <center> <point> <rotation angle> <plane> [point name] [color]`

## Parameters
This function takes 6 parameters:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | string  | Center point. | Required  | Required parameters have no default. |
| 2    | string  | The point to rotate. | Required  | Required parameters have no default. |
| 3    | string  | Rotation angle, see [[angle conventions|angle conventions]]. | Required | Required parameters have no default. |
| 4    | string  | The plane in which the rotation takes place. | Required  | Required parameters have no default. |
| 5    | string  | Name of the new point, see [[identifier conventions|identifier conventions]]. | Optional | Anonymous point, cannot be referenced directly. |
| 6    | string  | Display color of the point, see [[color conventions|color conventions]]. | Optional | `#000` |

## Example
Input:
`rotate A B 30d`

Effect:
Define an anonymous point as the point obtained by rotating point $B$ around point $A$ in plane $a$ counterclockwise when viewed from the negative direction of the $z$ axis (if the plane is parallel to the $z$ axis, view from the $y$ axis direction; if it is parallel to both the $y$ and $z$ axes, view from the $x$ direction) by $30^\circ$.

## Warnings and Errors
### Warning

| Warning | Cause | Suggested fix |
| ---- | ---- | --- |
| `This point has already been defined by <identifier>.` | This point coincides exactly with `<identifier>`. | Check whether this is expected. |

### Error
| Error | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check the value entered for parameter 1. |
| `Missing parameter 2.` | Required parameter 2 was not provided. | Check the value entered for parameter 2. |
| `Missing parameter 3.` | Required parameter 3 was not provided. | Check the value entered for parameter 3. |
| `Missing parameter 4.` | Required parameter 4 was not provided. | Check the value entered for parameter 4. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not satisfy [[coordinate conventions|coordinate conventions]]. | Check the value entered for parameter 1. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not satisfy [[coordinate conventions|coordinate conventions]]. | Check the value entered for parameter 2. |
| `Parameter 3 is invalid.` | The content of parameter 3 does not satisfy [[angle conventions|angle conventions]]. | Check the value entered for parameter 3. |
| `Parameter 4 is invalid.` | The content of parameter 4 does not satisfy [[plane conventions|plane conventions]]. | Check the value entered for parameter 4. |
| `Parameter 5 is invalid.` | The content of parameter 5 does not satisfy [[identifier conventions|identifier conventions]]. | Check the value entered for parameter 5. |
| `Parameter 6 is invalid.` | The content of parameter 6 does not satisfy [[color conventions|color conventions]]. | Check the value entered for parameter 6. |

## Notes
The content of the new point is stored as a string, but it is precomputed before being stored.

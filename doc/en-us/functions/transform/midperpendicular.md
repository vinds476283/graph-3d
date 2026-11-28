## Purpose
Construct the perpendicular bisector of two points, or of the perpendicular segment from a point to a given line or plane.

## Abbreviation
- `mpl` = `midperpendicular`

## Syntax
`midperpendicular <point> <point/line/plane> [line name] [color]`

## Parameters
This function takes 4 parameters:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | string  | Point. | Required  | Required parameters have no default. |
| 2    | string  | Point, line or plane. | Required  | Required parameters have no default. |
| 3    | string  | Name of the new point, see [[identifier conventions|identifier conventions]]. | Optional | Anonymous point, cannot be referenced directly. |
| 4    | string  | Display color of the point, see [[color conventions|color conventions]]. | Optional | `#000` |

## Example
Input:
`mpl A l _ #08f`

Effect:
Construct an anonymous perpendicular bisector of the perpendicular segment from point $A$ to line $l$; the color used in the figure is `#08F`.

## Warnings and Errors
### Warning

| Warning | Cause | Suggested fix |
| ---- | ---- | --- |
| `This line has already been defined by <identifier>.` | This line coincides exactly with `<identifier>`. | Check whether this is expected. |

### Error
| Error | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check the value entered for parameter 1. |
| `Missing parameter 2.` | Required parameter 2 was not provided. | Check the value entered for parameter 2. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not satisfy [[coordinate conventions|coordinate conventions]]. | Check the value entered for parameter 1. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not satisfy [[coordinate conventions|coordinate conventions]], [[line conventions|line conventions]] and [[plane conventions|plane conventions]]. | Check the value entered for parameter 1. |
| `Parameter 4 is invalid.` | The content of parameter 3 does not satisfy [[identifier conventions|identifier conventions]]. | Check the value entered for parameter 3. |
| `Parameter 5 is invalid.` | The content of parameter 4 does not satisfy [[color conventions|color conventions]]. | Check the value entered for parameter 4. |

## Notes
The content of the new line is stored as a string, but it is precomputed before being stored.

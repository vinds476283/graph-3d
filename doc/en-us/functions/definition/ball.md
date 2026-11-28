## Purpose
Defines a ball.

## Abbreviation
None

## Syntax
`ball <two points> [range] [name] [color]`

## Parameters
This function takes 4 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The ball, with the syntax described below. | Required  | Required parameters have no default.  |
| 2    | string  | Range, see [[range conventions|range conventions]]. | Optional | Entire domain.  |
| 3    | string  | Name of the ball, see [[identifier conventions|identifier conventions]]. | Optional | Anonymous ball; it cannot be referenced directly.  |
| 4    | string  | Display color of the ball, see [[color conventions|color conventions]]. | Optional | `#0008` |

A ball accepts the following 2 forms:
- Two points, the first is the center and the second is a point on the ball, e.g. `{|(0,0,0) (1,2,3)}`;
- One point and one value, the center and the radius respectively, e.g. `{|(0,0,0) 12}`.

## Example
Input 1:
`ball {|(0,0,0) (1,2,3)}`

Effect 1:
Defines a ball centered at the point $\left( 0,0,0 \right)$ with the point $\left( 1,2,3 \right)$ on the ball, marked with the color `#0008` in the figure.

Input 2:
`ball {|(0,0,0) 12} _ a #08f`

Effect 2:
Defines a ball centered at the point $\left( 0,0,0 \right)$ with radius $12$, marked with the color `#08f` in the figure.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This ball has already been defined by <identifier>.` | This ball is identical to `<identifier>` except for its color and name. | Check whether this is intended. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not meet the requirements. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[range conventions|range conventions]].  | Check how parameter 2 is filled in.  |
| `Parameter 3 is invalid.` | The content of parameter 3 does not match the [[identifier conventions|identifier conventions]].  | Check how parameter 2 is filled in.  |
| `Parameter 4 is invalid.` | The content of parameter 4 does not match the [[color conventions|color conventions]]. | Check how parameter 3 is filled in.  |
| `Ball syntax error 1.` | The ball is defined by its center and a point on the ball, but the two points coincide. | Check parameter 1.  |
| `Ball syntax error 2.` | The ball is defined by its center and a radius, but the radius is 0. | Check parameter 1.  |

## Notes
The content of a ball is stored as a string and is not precomputed.

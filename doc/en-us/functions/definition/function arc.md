## Purpose
Defines an arc.

## Abbreviation
None.

## Syntax
`arc <arc> [range] [name] [color]`

## Parameters
This function takes 4 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | Describes the arc, see below. | Required | Required parameters have no default.   |
| 2    | string  | Range, see [[range conventions|range conventions]]. | Optional  | Entire domain. |
| 3    | string  | Name of the arc, see [[identifier conventions|identifier conventions]]. | Recommended  | Anonymous arc; it cannot be referenced directly. |
| 4    | string  | Display color of the arc, see [[color conventions|color conventions]]. | Optional | `#000` |

An arc accepts the following 4 forms:
- `{|(0,0,0) (1,0,0)->(0,1,0)}`: the arc with center at the point $\left( 0,0,0 \right)$ and starting point $\left( 1,0,0 \right)$ that turns counterclockwise, as seen from the negative direction of the coordinate axis, to the point $\left( 0,1,0 \right)$;
- `{|(0,0,0) (1,0,0) <plane> <angle>}`: the arc with center at the point $\left( 0,0,0 \right)$ and starting point $\left( 1,0,0 \right)$ that turns counterclockwise by the given angle (as seen from the negative direction of the $z$ axis; if the plane is parallel to the $z$ axis, as seen from the $y$ axis direction; if it is parallel to the $y,z$ axes, as seen from the $x$ axis direction). A negative value means clockwise. See [[plane conventions|plane conventions]] for the plane syntax and [[angle conventions|angle conventions]] for the angle syntax;
- `{|(0,0,0) r=1}`: the circle with center at the point $\left( 0,0,0 \right)$ and radius $1$;
- `{|(0,0,0) (1,0,0) (0,1,0)}`: the circle passing through the points $\left( 0,0,0 \right)$, $\left( 1,0,0 \right)$ and $\left( 0,1,0 \right)$.

## Example
Input 1:
`arc {|(0,0,0) (1,0,0) (0,1,0)} {|x>=0}`

Effect 1:
Defines the anonymous part where $x\ge0$ of the circle passing through the points $\left( 0,0,0 \right)$, $\left( 1,0,0 \right)$ and $\left( 0,1,0 \right)$.

Input 2:
`arc {|(0,0,0) (1,0,0)->(0,1,0)} _ C #08f`

Effect 2:
Defines the arc named $C$ with center at the point $\left( 0,0,0 \right)$ and starting point $\left( 1,0,0 \right)$ that turns counterclockwise, as seen from the negative direction of the coordinate axis, to the point $\left( 0,1,0 \right)$, marked with the color `#08F` in the figure.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This arc has already been defined by <identifier>.` | This arc is identical to `<identifier>` except for its color and name. | Check whether this is intended. |
| `The arc angle exceeds a full turn.` | The arc is defined by its center, a plane and an angle, but the angle is more than one full turn, so the arc is drawn as a full circle. | Check whether this is intended. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not meet the requirements. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[range conventions|range conventions]]. | Check how parameter 2 is filled in.  |
| `Parameter 3 is invalid.` | The content of parameter 3 does not match the [[identifier conventions|identifier conventions]]. | Check how parameter 3 is filled in.  |
| `Parameter 4 is invalid.` | The content of parameter 4 does not match the [[color conventions|color conventions]]. | Check how parameter 4 is filled in.  |
| `Arc syntax error 1.` | The arc is defined by its center, a starting point and an end point, but the two points have different distances to the center. | Check parameter 1.  |
| `Arc syntax error 2.` | The arc is defined by its center, a plane and an angle, but the angle is 0. | Check parameter 1.  |
| `Arc syntax error 3.` | The arc is defined by its center and a radius, but the radius is 0. | Check parameter 1.  |
| `Arc syntax error 4.` | The arc is defined by three points on a circle, but the three points are collinear. | Check parameter 1.  |
| `The specified points are not on the specified plane.` | The arc is defined by its center, a plane and an angle, but the center or a point on the arc is not on that plane. | Check parameter 1.  |

## Notes
The content of an arc is stored as a string and is not precomputed.

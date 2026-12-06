## Purpose
Defines a plane.

## Abbreviation
- `plane` = `pl`

## Syntax
`plane <plane> [range] [name] [color]`

## Parameters
This function takes 4 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | Specifies the plane, see [[plane conventions|plane conventions]]. | Required  | Required parameters have no default.  |
| 2    | string  | Range, see [[range conventions|range conventions]]. | Optional | Entire domain.  |
| 3    | string  | Name of the plane, see [[identifier conventions|identifier conventions]]. | Optional | Anonymous plane; it cannot be referenced directly.  |
| 4    | string  | Display color of the plane, see [[color conventions|color conventions]]. | Optional | `#0008` |

## Example
Input 1:
`plane x+y+z=1 a`

Effect 1:
Defines the plane $a:x+y+z=1$, marked with the color `#0008` in the figure.

Input 2:
`plane {|(1,2,3) (2,4,5) (3,5,8)} _ #808080`

Effect 2:
Defines an anonymous plane passing through the points $\left( 1,2,3 \right) \left(2,4,5\right) \left(3,5,8\right)$, marked with the color `#808080` in the figure.

Input 3:
`plane n=(5,3,1) (2,3,5)`

Effect 3:
Defines an anonymous plane one of whose normal vectors is $\left( 5,3,1 \right)$ and which passes through the point $\left( 2,3,5 \right)$, marked with the color `#0008` in the figure.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This plane has already been defined by <identifier>.` | This plane is identical to `<identifier>` except for its color and name. | Check whether this is intended. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not match the [[plane conventions|plane conventions]]. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[range conventions|range conventions]].  | Check how parameter 2 is filled in.  |
| `Parameter 3 is invalid.` | The content of parameter 3 does not match the [[identifier conventions|identifier conventions]].  | Check how parameter 2 is filled in.  |
| `Parameter 4 is invalid.` | The content of parameter 4 does not match the [[color conventions|color conventions]]. | Check how parameter 3 is filled in.  |
| `Plane syntax error 1.` | The plane in parameter 1 is defined by three points, but these three points lie on the same line. | Check the plane syntax.  |
| `Plane syntax error 2.` | The plane in parameter 1 is defined by two lines, but these two lines coincide. | Check the plane syntax.  |
| `Plane syntax error 3.` | The plane in parameter 1 is defined by an equation, but the equation is not syntactically valid or does not describe a plane. | Check the plane syntax.  |

## Notes
The content of a plane is stored as a string and is not precomputed.

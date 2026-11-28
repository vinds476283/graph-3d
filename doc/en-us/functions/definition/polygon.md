## Purpose
Defines a polygon.

## Abbreviation
None.

## Syntax
`polygon <point 1> <point 2> <point 3> [point 4] ... | [name] [color]`

## Parameters
This function takes an arbitrary number of parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | The first point. | Required  | Required parameters have no default.  |
| 2    | string  | The second point. | Required  | Required parameters have no default.  |
| 3    | string  | The third point. | Required  | Required parameters have no default.  |
| 4,...    | string  | More points.  | Optional  | Empty.  |
| Pipe  | string  | If the last parameters are given, this pipe must be written.  | Conditionally required | Empty.  |
| Second to last  | string  | Name of the variable to assign, see [[identifier conventions|identifier conventions]].  | Optional  | Not assigned; output directly.  |
| Last  | string  | Display color of the polygon, see [[color conventions|color conventions]]. | Optional | `#0008` |

## Example
Input:
`polygon 0,0,0 1,1,0 1,1,1`

Effect:
Defines an anonymous polygon by connecting the vertices $\left( 0,0,0 \right), \left( 1,1,0 \right), \left( 1,1,1 \right)$ in order and joining the last vertex back to the first, marked with the color `#0008` in the figure.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This polygon has already been defined by <identifier>.` | This polygon is identical to `<identifier>` except for its color and name. | Check whether this is intended. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Missing parameter 2.` | Required parameter 2 was not provided. | Check how parameter 2 is filled in. |
| `Missing parameter 3.` | Required parameter 3 was not provided. | Check how parameter 3 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not match the [[coordinate conventions|coordinate conventions]].  | Check how parameter 1 is filled in.  |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[coordinate conventions|coordinate conventions]].  | Check how parameter 2 is filled in.  |
| `Parameter n is invalid.` | The content of parameter $n$ does not match the [[coordinate conventions|coordinate conventions]].  | Check how parameter $n$ is filled in.  |
| `Invalid identifier.` | The content of the last parameter does not match the [[identifier conventions|identifier conventions]].  | Check how parameter 3 is filled in.  |
| `The specified points are not in the same plane.` |  The first method is used, but the specified points are not in the same plane.  | Check how parameters 1, 2, 3, ... are filled in.  |

## Notes
The content of a polygon is stored as a string and is not precomputed.

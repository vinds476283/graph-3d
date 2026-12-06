## Purpose
Defines a point.

## Abbreviation
- `p` = `point`

## Syntax
`point <coordinate> [name] [color]`

## Parameters
This function takes 3 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | Coordinate of the point, see [[coordinate conventions|coordinate conventions]]. | Required  | Required parameters have no default.  |
| 2    | string  | Name of the point, see [[identifier conventions|identifier conventions]]. | Optional | Anonymous point; it cannot be referenced directly.  |
| 3    | string  | Display color of the point, see [[color conventions|color conventions]]. | Optional | `#000` |

## Example
Input 1:
`p (0,1,2) A #08F`

Effect 1:
Defines the point $A~\left( 0,~1,~2 \right)$, marked with the color `#08F` in the figure.

Input 2:
`p (1,1,1) _ #808080`

Effect 2:
Defines an anonymous point $A~\left( 1,~1,~1 \right)$, marked with the color `#808080` in the figure.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This point has already been defined by <identifier>.` | This point is identical to `<identifier>` except for its color and name. | Check whether this is intended. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not match the [[coordinate conventions|coordinate conventions]]. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[identifier conventions|identifier conventions]].  | Check how parameter 2 is filled in.  |
| `Parameter 3 is invalid.` | The content of parameter 3 does not match the [[color conventions|color conventions]]. | Check how parameter 3 is filled in.  |

## Notes
The content of a point is stored as a string and is not precomputed.

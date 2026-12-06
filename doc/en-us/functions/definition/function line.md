## Purpose
Defines a line.

## Abbreviation
- `l` = `line`
- `segment <line>` = `line <line> segment`
- `ray <line>` = `line <line> ray`

## Syntax
`line <line> [range] [name] [type] [color]`

## Parameters
This function takes 5 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | Describes the line, see [[line conventions|line conventions]]. | Required | Required parameters have no default.   |
| 2    | string  | Range, see [[range conventions|range conventions]]. | Optional  | Entire domain. |
| 3    | string  | Name of the line, see [[identifier conventions|identifier conventions]]. | Recommended  | Anonymous line; it cannot be referenced directly. |
| 4    | string  | Line type: `segment` or `s` for a segment, `line` or `l` for a line, `ray` or `r` for a ray.  | Recommended  | line |
| 5    | string  | Display color of the line, see [[color conventions|color conventions]]. | Optional | `#000` |

## Example
Input 1:
`l {|(0,1,2) (3,2,5)} {|x>=0}`

Effect 1:
Defines the anonymous part of the line through the points $\left( 0,1,2 \right)$ and $\left( 3,2,5 \right)$ where $x\ge0$.

Input 2:
`l {|(0,1,2) A} l r #08f`

Effect 2:
Defines the ray named $l$ that starts at the point $\left( 0,1,2 \right)$ and passes through the point $A$, marked with the color `#08F` in the figure.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This line has already been defined by <identifier>.` | This line is identical to `<identifier>` except for its color and name. | Check whether this is intended. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not match the [[line conventions|line conventions]]. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[range conventions|range conventions]]. | Check how parameter 3 is filled in.  |
| `Parameter 3 is invalid.` | The content of parameter 3 does not match the [[identifier conventions|identifier conventions]]. | Check how parameter 3 is filled in.  |
| `Parameter 4 is invalid.` | The content of parameter 4 is not one of the preset values. | Check how parameter 4 is filled in.  |
| `Parameter 5 is invalid.` | The content of parameter 5 does not match the [[color conventions|color conventions]]. | Check how parameter 5 is filled in.  |
| `Line syntax error.` | The two points that define the line in parameter 1 coincide. | Check the line syntax.  |

## Notes
The content of a line is stored as a string and is not precomputed.

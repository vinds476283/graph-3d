## Purpose
Draws the graph of a given function or equation.

## Abbreviation
- `f` = `function`

## Syntax
`function <function> [range] [name] [color]`

## Parameters
This function takes 4 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string  | Specifies the function; the accepted content is similar to the [[number conventions|number conventions]]. | Required  | Required parameters have no default.  |
| 2    | string  | Range, see [[range conventions|range conventions]]. | Optional | Entire domain.  |
| 3    | string  | Name of the function, see [[identifier conventions|identifier conventions]]. | Optional | Anonymous surface; it cannot be referenced directly.  |
| 4    | string  | Display color of the function, see [[color conventions|color conventions]]. | Optional | `#0008` |

## Example
Input:
`f z=x+\sin y`

Effect:
Draws the graph of the function $z=x+\sin y$.

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This function has already been defined by <identifier>.` | This function is identical to `<identifier>` except for its name and color. | Check whether this is intended.  |
| `The function is always undefined in the specified range.` | The function is always undefined over the entire domain or over the range given in parameter 2. | Check whether this is intended. |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `The function cannot be understood.` | The function is neither an inline formula (or an ambiguous one), nor $\rm\LaTeX$, nor Wolfram Language code. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[range conventions|range conventions]].  | Check how parameter 2 is filled in.  |
| `Parameter 3 is invalid.` | The content of parameter 3 does not match the [[identifier conventions|identifier conventions]].  | Check how parameter 3 is filled in.  |
| `Parameter 3 is invalid.` | The content of parameter 3 does not match the [[color conventions|color conventions]].  | Check how parameter 3 is filled in.  |

## Notes
The content of a function is stored as a string and is not precomputed.

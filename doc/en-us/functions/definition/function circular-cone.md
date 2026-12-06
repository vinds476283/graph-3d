## Purpose
Define a cone.

## Abbreviation
- `cone` = `circular-cone`

## Syntax
`circular-cone <base center> <apex> <base radius> [name] [color]`

## Parameters
This function takes 5 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string | Center of the base. | Required | Required parameters have no default. |
| 2    | string | Apex. | Required | Required parameters have no default. |
| 3    | string | Radius of the base. | Required | Required parameters have no default. |
| 4    | string | Name of the variable to assign, see [[identifier conventions|identifier conventions]]. | Optional | Do not assign; print the result. |
| 5    | string | Display color, see [[color conventions|color conventions]]. | Optional | `#0008` |

## Example
Input:
`cone (0,0,0) (1,1,1) 3`

Effect:
Define an anonymous cone whose base center is the point $\left( 0,0,0 \right)$, apex is the point $\left( 0,0,0 \right)$ and base radius is $3$.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This cone has already been defined by <identifier>.` | This cone is exactly the same as `<identifier>` except for the color and the identifier. | Check whether this is expected. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Missing parameter 2.` | Required parameter 2 was not provided. | Check how parameter 2 is filled in. |
| `Missing parameter 3.` | Required parameter 3 was not provided. | Check how parameter 3 is filled in. |
| `Invalid parameter 1.` | Parameter 1 does not follow [[coordinate conventions|coordinate conventions]]. | Check how parameter 1 is filled in. |
| `Invalid parameter 2.` | Parameter 2 does not follow [[coordinate conventions|coordinate conventions]]. | Check how parameter 2 is filled in. |
| `Invalid parameter 3.` | Parameter 3 does not follow [[coordinate conventions|coordinate conventions]]. | Check how parameter 3 is filled in. |
| `Invalid identifier.` | Parameter 4 does not follow [[identifier conventions|identifier conventions]]. | Check how parameter 4 is filled in. |
| `Invalid color.` | Parameter 5 does not follow [[color conventions|color conventions]]. | Check how parameter 5 is filled in. |
| `The apex and the base center are the same point.` | Literally. | Check how parameters 1 and 2 are filled in. |

## Notes
The cone is stored as a string and is not precomputed.

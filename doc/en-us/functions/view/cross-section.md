## Purpose
View the geometry of a cross section.

## Abbreviation
- `cs` = `cross-section`

## Syntax
`cross-section <plane>`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | String  | The plane to use, see [[plane conventions|plane conventions]]. | Required  | Required parameters have no default. |

## Example
Input 1:
`cs 2x+y+z=1`

Effect 1:
Shows the cross section of the plane $2x+y+z=1$.

Input 2:
`cs {|A B C}`

Effect 2:
Shows the plane that passes through points $A,~B,~C$.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `The same cross section is already displayed.` | This cross section is already being displayed. | Check whether this is expected. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | Parameter 1 does not match the [[plane conventions|plane conventions]]. | Check how parameter 1 is filled in. |

## Notes
The cross section is saved with the file.


## Purpose
Modify content that has already been defined.

## Abbreviation
None.

## Syntax
`edit <function>`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | function | The content to modify. | Required | Required parameters have no default. |

## Example
Input 1:
`edit v a 12`

Effect 1:
Change the variable $a$ to $a=12$.

Input 2:
`edit p (0,1,2) A #08F`

Effect 2:
Change the point $A$ to $A~\left( 0,~1,~2 \right)$, marked with the color `#08F` in the figure.

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Nothing was modified.` | The content is exactly the same before and after the modification. | Check whether this is expected. |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 is not given. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | The function in parameter 1 is not any existing function. | Check how parameter 1 is filled in. |
| `Parameter 1 error:<error message>` | The content of parameter 1 does not conform to the syntax of the corresponding function. | Look up the error in the documentation of the corresponding function using `<error message>`. |

## Notes
None.

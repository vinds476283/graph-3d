## Purpose
Delete content that has already been defined.

## Abbreviation
- `d` = `delete`

## Syntax
`delete <content type> <identifier>`

## Parameters
This function takes 2 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string | The type of the content to delete; the code is the same as the function used to define it. | Required | Required parameters have no default. |
| 2    | string | The content to delete: use its identifier, or the description for anonymous content. | Required | Required parameters have no default. |

## Example
Input 1:
`d v a`

Effect 1:
Delete the variable $a$.

Input 2:
`d l {|(0,1,2) (1,2,3)}`

Effect 2:
Delete the anonymous line through the points $\left( 0,1,2 \right)$ and $\left( 1,2,3 \right)$.

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `The content was not found.` | The identifier used. | Check whether this is expected. |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 is not given. | Check how parameter 1 is filled in. |
| `Missing parameter 2.` | Required parameter 2 is not given. | Check how parameter 2 is filled in. |
| `Parameter 1 is invalid.` | The content type in parameter 1 is not any content type. | Check how parameter 1 is filled in. |

## Notes
None.

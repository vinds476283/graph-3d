## Purpose
Show all content of a certain type and its definition.

## Abbreviation
None.

## Syntax
`show <content type>`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string | The type of content to show; the code is the same as the function used to define it. | Required | Required parameters have no default. |

## Example
Input 1:
`show v`

Effect 1:
Show all variables and their definitions.

Input 2:
`show line`

Effect 2:
Show all lines and their definitions.

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This type has no content.` | There is no content of that type. | Check whether this is expected. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Invalid parameter 1.` | The content type is not a valid content type. | Check how parameter 1 is filled in. |

## Notes
None.

## Purpose
Get the data of a content.

## Abbreviation
None.

## Syntax
`data <content>`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | string | The identifier of the content. | Required | Required parameters have no default. |

## Example
Input 1:
`data v a`

Effect 1:
If $a=12$ was defined earlier, the output is `"a": "12"`.

Input 2:
`data p A`

Effect 2:
If the point $A$ was defined earlier as the point with coordinates $\left( 0,~1,~2 \right)$ marked with the color `#08F`, the output is `"A": "(0,1,2) #08F"`

## Warnings and Errors

### Warning
None.

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 is not given. | Check how parameter 1 is filled in. |
| `The content referenced by parameter 1 does not exist` | Parameter 1 tries to find an already defined content, but it is not actually defined. | Check whether content with that identifier exists. |

## Notes
None.

## Purpose
Define new content by symmetry.

## Abbreviation
- `sym` = `symmetry`

## Syntax
`symmetry <original content> <center of symmetry> [name] [color]`

## Parameters
This function takes 4 parameters:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | string  | Original content, such as a point, line, plane, and so on. | Required  | Required parameters have no default. |
| 2    | string  | Center of symmetry, such as a point, line, plane, and so on. | Required  | Required parameters have no default. |
| 3    | string  | Name of the new content, see [[identifier conventions|identifier conventions]]. | Optional | Anonymous content, cannot be referenced directly. |
| 4    | string  | Display color of the new content, see [[color conventions|color conventions]]. | Optional | `#000` |

## Example
Input 1:
`sym A l A' #08F`

Effect 1:
Define point $A'$ as the symmetric point of point $A$ about line $l$, marked with color `#08F` in the figure.

Input 2:
`sym C_1 A _ #012`

Effect 2:
Define an anonymous arc as the arc symmetric to arc $C_1$ about point $A$, marked with color `#012` in the figure.

## Warnings and Errors
### Warning

| Warning | Cause | Suggested fix |
| ---- | ---- | --- |
| `The <content type> has already been defined with <identifier>.` | The `<content type>` coincides exactly with `<identifier>`. | Check whether this is expected. |

### Error
| Error | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check the value entered for parameter 1. |
| `Missing parameter 2.` | Required parameter 1 was not provided. | Check the value entered for parameter 1. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not match the format of the corresponding content. | Check the value entered for parameter 1. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the format of the corresponding content. | Check the value entered for parameter 2. |
| `Parameter 3 is invalid.` | The content of parameter 3 does not satisfy [[identifier conventions|identifier conventions]]. | Check the value entered for parameter 3. |
| `Parameter 4 is invalid.` | The content of parameter 4 does not satisfy [[color conventions|color conventions]]. | Check the value entered for parameter 3. |

## Notes
The new content is stored as a string, but it is precomputed before being stored.

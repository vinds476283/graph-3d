## Purpose
View the graph from a specific direction.

## Abbreviation
None.

## Syntax
`view <view>`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | String  | View direction; accepts preset values or values in hkl notation, see the table below. | Required  | Required parameters have no default. |

View preset table:

| Preset | Effect |
| --- | --- |
| x | Positive direction of the $x$ axis |
| y | Positive direction of the $y$ axis |
| z | Positive direction of the $z$ axis |
| x+ | Positive direction of the $x$ axis |
| y+ | Positive direction of the $y$ axis |
| z+ | Positive direction of the $z$ axis |
| x- | Negative direction of the $x$ axis |
| y- | Negative direction of the $y$ axis |
| z- | Negative direction of the $z$ axis |
| z- | Negative direction of the $z$ axis |
| oblique-second-measurement | Cabinet projection view |
| obm | Cabinet projection view |

## Example
Input 1:
`view x`

Effect 1:
The view turns to the positive direction of the $x$ axis.

Input 2:
`view obm`

Effect 2:
The view turns to the cabinet projection view.

Input 3:
`view 125`

Effect 3:
The view turns to the [125] view in hkl notation.

## Warnings and Errors
### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Same as the previous view.` | The view is exactly the same before and after this function. | Check whether this is expected. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | Parameter 1 matches neither a preset nor hkl notation. | Check how parameter 1 is filled in. |

## Notes
The view is saved with the file.


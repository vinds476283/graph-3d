## Purpose
Construct a plane through a point parallel to a given plane.

## Abbreviation
- `pp` = `parallel-plane`

## Syntax
`parallel-plane <point> <plane> [line name] [color]`

## Parameters
This function takes 4 parameters:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | string  | Point. | Required  | Required parameters have no default. |
| 2    | string  | Plane. | Required  | Required parameters have no default. |
| 3    | string  | Name of the new point, see [[identifier conventions|identifier conventions]]. | Optional | Anonymous point, cannot be referenced directly. |
| 4    | string  | Display color of the point, see [[color conventions|color conventions]]. | Optional | `#000` |

## Example
Input:
`pp A a _ #08f`

Effect:
Construct an anonymous plane through point $A$ parallel to plane $a$; the color used in the figure is `#08F`.

## Warnings and Errors
### Warning

| Warning | Cause | Suggested fix |
| ---- | ---- | --- |
| `This plane has already been defined by <identifier>.` | This plane coincides exactly with `<identifier>`. | Check whether this is expected. |

### Error
| Error | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check the value entered for parameter 1. |
| `Missing parameter 2.` | Required parameter 2 was not provided. | Check the value entered for parameter 2. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not satisfy [[coordinate conventions|coordinate conventions]]. | Check the value entered for parameter 1. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not satisfy [[line conventions|line conventions]] and [[plane conventions|plane conventions]]. | Check the value entered for parameter 1. |
| `Parameter 3 is invalid.` | The content of parameter 3 does not satisfy [[identifier conventions|identifier conventions]]. | Check the value entered for parameter 3. |
| `Parameter 4 is invalid.` | The content of parameter 4 does not satisfy [[color conventions|color conventions]]. | Check the value entered for parameter 4. |

## Notes
The content of the new plane is stored as a string, but it is precomputed before being stored.

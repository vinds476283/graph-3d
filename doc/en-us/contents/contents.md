## Parameter conventions
| Parameter convention | Link |
| --- | --- |
| Identifier | [[identifier conventions|identifier conventions]] |
| Number | [[number conventions|number conventions]] |
| Coordinate | [[coordinate conventions|coordinate conventions]] |
| Line | [[line conventions|line conventions]] |
| Plane | [[plane conventions|plane conventions]] |
| Color | [[color conventions|color conventions]] |
| Angle | [[angle conventions|angle conventions]] |
| Range | [[range conventions|range conventions]] |

## Features
| Function (abbreviation) | Link | Summary | Syntax |
| --- | --- | --- | --- |
| `approx` | [[approx|approx]] | Approximate a decimal | `{approx\|<code>\|[precision]\|[rounding rule]\|[resulting data type]}` |
| ` ` | [[features|grouping]] | Turn content containing spaces into a single unit | `{\|<some content> [some content] [some content] ...}` |
| `for` | [[for|for]] | Execute several contents in order | `{for\|<content 1>\|<content 2>\|...}` |

## Functions
### Settings
| Function (abbreviation) | Link | Summary | Syntax |
| --- | --- | --- | --- |
| `setting` | [[setting|setting]] | Read settings | `setting [mode]` |
| `restore-setting-default` | [[restore-setting-default|restore-setting-default]] | Restore settings to their defaults | `restore-setting-default` |
| `language` | [[language|language]] | Set the language | `lang <language>` |
| `auto-save` | [[auto-save|auto-save]] | Automatic saving | `auto-save [switch]` |
| `save` | [[save|save]] | Save manually | `save` |
| `never-remind` | [[never-remind|never-remind]] | Toggle the overload reminder | `never-remind [switch]` |
| `style` | [[style|style]] | Set light or dark mode | `style [switch]` |
| `auto-check-update` | [[auto-check-update|auto-check-update]] | Toggle automatic update checks | `auto-check-update [switch]` |
| `auto-update` | [[auto-update|auto-update]] | Toggle automatic updates | `auto-update [switch]` |
| `check-update` | [[check-update|check-update]] | Check for updates once manually | `check-update` |
| `version`(`-v`) | [[version|version]] | Show the software version | `version` |

### General
| Function (abbreviation) | Link | Summary | Syntax |
| --- | --- | --- | --- |
| `edit` | [[edit|edit]] | Modify already defined content | `edit <function>` |
| `delete`(`d`) | [[delete|delete]] | Delete already defined content | `delete <content type> <identifier>` |
| `data` | [[data|data]] | Get the settings of a piece of content | `data <content>` |
| `show` | [[show|show]] | Show all content of a type and its definition | `show <content type>` |
| `define` | [[define|define]] | Define a custom function | `def [definition mode] {|<name>} {|<function>}` |
| `undo` | [[undo|undo]] | Undo several operations | `undo [count]` |
| `redo` | [[redo|redo]] | Redo the operations just undone | `redo [count]` |
| `open` | [[open|open]] | Open a file | `open <path> [open mode]` |
| `new` | [[new|new]] | Create a new file | `new [open mode]` |
| `document`(`doc`, `?`) | [[document|document]] | Open the documentation | `document [document content] [open mode]` |

### View
| Function (abbreviation) | Link | Summary | Syntax |
| --- | --- | --- | --- |
| `view` | [[view|view]] | Rotate the viewpoint | `view <viewpoint>` |
| `cross-section`(`cs`) | [[cross-section|cross-section]] | View the cross-section | `cross-section <plane>` |

### Definition
| Function (abbreviation) | Link | Summary | Syntax |
| --- | --- | --- | --- |
| `variable`(`v`)  | [[variable|variable]] | Define a value   | `variable <number> <variable name>`  |
| `point`(`p`) | [[point|point]] | Define a point  | `point <coordinate> [point name] [color]` |
| `line`(`l`)  | [[line|line]] | Define a line   | `line <line> [range] [line name] [line type] [color]`  |
| `plane` | [[plane|plane]] | Define a plane   | `plane <plane> [range] [name] [color]` |
| `polygon` | [[polygon|polygon]] | Define a polygon | `polygon <point 1> <point 2> <point 3> [point 4] ... \| [name] [color]` |
| `arc` | [[arc|arc]] | Define an arc | `arc <arc> [range] [arc name] [color]` |
| `ball` | [[ball|ball]] | Define a ball | `ball <two points> [range] [name] [color]` |
| `circular-cylinder`(`cylinder`) | [[circular-cylinder|circular-cylinder]] | Define a cylinder | `circular-cylinder <base center> <top center> <base radius> [name] [color]` |
| `circular-cone`(`cone`) | [[circular-cone|circular-cone]] | Define a cone | `circular-cone <base center> <apex> <base radius> [name] [color]` |
| `function`(`f`) | [[function|function]] | Plot the graph of a given function or equation | `function <function> [range] [name] [color]` |
| `range` | [[range|range]] | Define a range | `range <range> <name>` |
| `vector` | [[vector|vector]] | Define a vector | `vector <vector> <name>` |

### Transform
| Function (abbreviation) | Link | Summary | Syntax |
| --- | --- | --- | --- |
| `angular-bisector-plane`(`abp`) | [[angular-bisector-plane|angular-bisector-plane]] | Construct an angle-bisector plane | `angular-bisector-plane <line> <line or plane> [line name] [color]` |
| `angular-bisector`(`ab`) | [[angular-bisector|angular-bisector]] | Construct an angle bisector | `angular-bisector <line> <line or plane> [line name] [color]` |
| `midperpendicular`(`mpl`) | [[midperpendicular|midperpendicular]] | Construct a perpendicular bisector | `midperpendicular <point> <point/line/plane> [line name] [color]` |
| `midpoint`(`mp`) | [[midpoint|midpoint]] | Find the midpoint | `midpoint <point> <point/line/plane> [point name] [color]` |
| `parallel-line`(`pl`) | [[parallel-line|parallel-line]] | Construct a parallel line through a point | `parallel-line <point> <line/plane> [line name] [color]` |
| `parallel-plane`(`pp`) | [[parallel-plane|parallel-plane]] | Construct a parallel plane through a point | `parallel-plane <point> <plane> [line name] [color]` |
| `rotate` | [[rotate|rotate]] | Rotate around a point | `rotate <center> <point> <rotation angle> <plane> [point name] [color]` |
| `symmetry`(`sym`) | [[symmetry|symmetry]] | Reflect (symmetry) | `symmetry <original content> <center of symmetry> [name] [color]` |
| `translate`(`move`) | [[translate|translate]] | Translate a point | `translate <original point> <vector> [point name] [color]` |
| `vertical`(`ver`) | [[vertical|vertical]] | Construct a perpendicular line or segment | `vertical <point> <line/plane> [perpendicular line/segment] [line name] [color]` |

### Calculations
| Function (abbreviation) | Link | Summary | Syntax |
| --- | --- | --- | --- |
| `angle`(`angle point`, `angle line`, `angle line-plane`, `angle plane`) | [[angle|angle]] | Measure an angle | `angle point <center> <point 1> <point 2> [name]`<br>`angle line <line 1> <line 2> [name]`<br>`angle line-plane <line> <plane> [name]`<br>`angle plane <plane 1> <plane 2> [name]` |
| `area`(`S`, `area point`, `area plane`) | [[area|area]] | Measure an area | `area point <point 1> <point 2> <point 3> [point 4] ... \| [name]`<br>`area plane <plane> [name]` |
| `length`(`length point`, `length line`) | [[length|length]] | Measure a length | `length point <point 1> <point 2> [name]`<br>`length line <segment> [name]` |
| `unit-normal-vector`(`unv`) | [[unit-normal-vector|unit-normal-vector]] | Find the unit normal vector of a plane | `unit-normal-vector <plane> [name]` |

## Common Warnings and Errors
### Warning

| Warning | Cause | Suggested fix |
| ---- | ---- | --- |
| `Too many parameters.` | More parameters were supplied than accepted; extra parameters are ignored automatically. | Check that this is intended.  |

### Error
| Error | Cause | Suggested fix |
| ---- | ---- | --- |
| `Function not found.` | The function is neither a preset function nor has it ever been defined with [[define|define]]. | Check whether the function is correct; note that names are case-sensitive. |
| `Duplicate identifier.` | The name in the parameters defining this content is already used by another item of the same type. | Use a new identifier; to modify a value, prefix the whole command with edit.  |
| `The specified range does not exist.` | A defined range was used, but it has not actually been defined. | Check that the value exists. |
| `The specified value in parameter <> does not exist.` | A defined value was used in parameter `<>`, but it has not actually been defined. | Check that the value exists. |
| `The specified point in parameter <> does not exist.` | A defined point was used in parameter `<>`, but it has not actually been defined. | Check that the point exists. |
| `The specified line in parameter <> does not exist.` | A defined line was used in parameter `<>`, but it has not actually been defined. | Check that the line exists. |
| `The specified plane in parameter <> does not exist.` | A defined plane was used in parameter `<>`, but it has not actually been defined. | Check that the plane exists. |

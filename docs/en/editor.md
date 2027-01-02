# Editor

`skald edit` opens an editor around the running game: the picture in full graphics in the middle, the hierarchy of the scene, an inspector, the files of the game with rendered previews, the environment, a console and the history around it.

![The Skald editor: the objects of the scene on the left, a stone gate in a mountain valley in the middle, the components of the selected crystal on the right, the files of the game below](../media/site/editor.webp)

```sh
skald edit                          # game and scene of last time
skald edit --scene harbour
skald edit --projects               # begin with the list of projects, also inside of a game
```

It reads and writes the same text files as everybody else, see [Working beside others](#working-beside-others). New here? Follow the next section.

## Your first game, step by step

From a double click to a finished game, without a command line, in five short steps. [Your first game in the editor](first-game-editor.md) shows every step in a picture: walls, coins, a door, a display and a mistake to find.

### 1. Create a project

On Windows, unpack the whole ZIP file first, then double click `skald.exe` in the new folder. The program is not signed: if Windows warns, choose *More info*, then *Run anyway*. Elsewhere type `skald edit` in a folder that is not a game. The window with your projects opens, the first time at *New project*.

Choose *Third person*, type a name of the letters a–z, digits, `_` and `-`, or leave `mygame`, and press *Create project*. Its models and textures are made now, then the editor opens it. The first start takes longer than later ones, because everything is prepared for your graphics card: the picture says how far it is. If the game cannot be loaded, the reason stands there instead, for example a graphics card that can only show 2D games. The kinds with *2D* in their name run on such a card.

The editor begins with its start page. Click the picture `start` under *Scenes*. If you would like to be shown around, click *First steps* instead, see [below](#first-steps).

### 2. Put something there

Hold the right mouse button over the picture and fly with W A S D to a free place in the meadow. In the panel *Files* at the bottom choose *Models* and drag `menhir0`, a standing stone, into the picture. It stays selected: W shows arrows to move it, E rings to turn it.

A model is only a picture, figures walk through it. In the panel *Inspector* on the right press the plus at *Collider*: now a box that fits the model stops them.

Press F2, type `stone` and Enter. Scripts find the thing by this name.

### 3. Write a script

*File* › *Open the script of the scene* opens `scripts/start.luau` in the panel *Scripts* beside the scene. Add this line above `function tick(dt)`:

```lua
local stone = world:find("stone")
```

and this one as the first line inside that function, directly below `function tick(dt)`:

```lua
    stone.yaw = time.now * 40 -- degrees: one turn takes nine seconds
```

[Scripting](scripting.md) lists everything a script can do, [building blocks](building-blocks.md) what is ready to use, and [Scripts](#scripts) below what the panel can do and how to work in your own text editor instead.

### 4. Play

Ctrl+S saves the scene and the script, F5 plays it in the panel *Game*. Walk to the stone with W A S D: it turns, and you bump into it. Shift+F1 gives the mouse back, F5 stops, and everything stands where it stood before.

If the script has a mistake, the picture says so, and the panel *Console* at the bottom has the message. A click on either opens the script at that line.

### 5. Build the game

*File* › *Build the game* says how long it takes, then checks everything in the panel *Build* and packs the game with its program into the folder `dist` of the project. *Play it* starts the finished game, *Open its folder* shows it: this folder is what you give to others, they need nothing else. If something is wrong, the panel lists it, and a click opens the file. [Shipping a game](shipping.md) has the rest.

## Projects

Outside of a game `skald edit` opens a window with your projects. On Windows, a double click on `skald.exe` does the same, without a console.

*New project* shows every [kind of game](kinds-of-games.md) with a picture and a sentence. Choose one, give it a name and a folder, and it is created and opens: the same game that `skald new` makes. New projects go to the folder `Skald` in your documents unless you choose another one. If a name cannot be used or the folder exists already, the window says so before anything is written. If the kind needs [packages](packages.md), they are loaded right after that. Without a connection the project is there but cannot start yet: the window says so, *Load again* tries once more, and it names the kinds that need no connection. If something of it is not made by Skald, the window first shows what comes and from whom. Only *Yes, load them* loads it. Below the kinds stand the [examples](examples.md), whole games that are loaded when you create a project from one. Without a connection the window shows those it knows from last time, or says why there are none.

*Open project* looks for a folder with a `game.toml`. You can also drop such a folder into the window. *Recent* shows what you had open last, with a picture of the scene. The cross takes a project off the list and leaves its folder alone. Projects whose folder is gone are marked, and *Remove the missing ones* clears them away.

While you work, the menu *File* has *New project*, *Open project*, *Recent projects* and *Close project*. The editor asks about changes that are not saved, then it starts again with the other project.

*File* › *Project settings* opens the panel *Project* with what every game needs:

| | |
|---|---|
| Title, version, speed | the keys of [`game.toml`](scene-format.md#gametoml): the pictures per second the engine aims for, and whether every scene is loaded at the start or only the one it needs |
| Scenes | all of them, and the one the game begins with. A click opens one, its menu makes it the first, renames, copies or deletes it, see [Names](#names), or leaves it out of the finished game, for example one for trying things out. *New scene* begins with a camera and a lamp |
| Kind of game | what follows from the files: flat or not, for one computer or for several. Below are the parts a game can have, such as several players, a story or options of its own. A click opens a part the game has, and for the others the page of the manual that adds it. The kind chosen under *New project* is only a beginning, every part works in every game |
| Icon | a square PNG or JPG of at least 256×256 pixels next to `game.toml`, see [name, version and icon](shipping.md#name-version-and-icon) |
| Window | whether the game begins in a window or on the whole screen, and how large. Both go to `[defaults]` in [`settings.toml`](settings.md#a-games-own-options-settingstoml), players can change them in the menu |
| What each quality means | the five from `low` to `cinematic` that a player can choose, and what differs in this game, such as fewer rays at `high` because its scenes look the same with them. It goes to [`[presets]`](settings.md#quality) in `settings.toml`. With *For: The open scene* it goes to the same table of that [scene](settings.md#a-quality-for-one-scene) and counts only there |
| Finished game | *Build the game* asks and then begins in the panel [*Build*](#building-the-finished-game) |

## Working beside others

The editor reads and writes the same text files as everybody else. Comments, order and spelling of the files stay as they are. A copy takes along the comments that stand directly at the thing, but not the heading of a section above it, a line such as `# -------- Gate`. An agent or a text editor may change the same scene at the same time: the change appears in the picture, glows violet for a moment and is a step in the history like any other. If both sides changed the same key of the same thing, the history panel asks which one to keep. Everything else is merged.

The panel *Review* lists what others changed, bundled by task: what an agent called its task, or what one of them did until it was silent for a minute. Each thing is a card with its keys, the old and the new value. A click shows it in the picture.

![The panel Review beside the scene: Claude changed a lamp and a market stall, Codex moved a cart, each change has the old and the new value and buttons to accept or reject it](../media/site/editor-review.webp)

| Button | |
|---|---|
| *Accept* | The change counts already, only the mark goes |
| *Reject* | Takes back exactly this, as a step of its own in the history. Your own changes to the same thing stay, and so does a value that somebody changed again since. The editor says which |

Both stand at the task, at each thing and at each key, and in the inspector below every field that was changed. If you hung something below an object that goes away, the editor asks whether it moves up. The status bar says how many changes are waiting, and the hierarchy shows them in violet.

Not everybody wants such a list. The buttons at the top of *Review*, also in *Settings* and in Ctrl+K, choose for all agents and all projects:

| | |
|---|---|
| *Review afterwards* | Changes count at once, and you look through them when you like |
| *Ask first* | Nothing changes until you say yes. What an agent asks for stands at the top of *Review* |
| *Off* | Changes count at once and wait for nothing. What was in the list counts as accepted. *Bring the list back* undoes the choice |

With *Ask first* a card says what would change, with the old and the new value. *Accept* does it, *Reject* drops it, and the cross in front of a value leaves out only this one.

The eye on a card shows the scene as it would be, before anything has happened. The eye beside the name of a task does so for everything that waits in it. A bar above the scene switches between *Before* and *After*, and has *Accept* and *Reject*. Handles and symbols are there in *Before* only. The cross ends the preview, and the card still waits. If you change something yourself meanwhile, the preview takes it along; while you drag, it goes back to *Before*. It ends when you play or open another scene. *Compare before and after a proposal* in Ctrl+K does the same, and takes a key of your own under *Settings*. Whole files that are moved, copied or deleted cannot be looked at this way.

*Ask first* and the list hold for every command that changes the game, not only for objects: a new model, a landscape, a scene in the old form. What counts only in the running game, such as `skald set` and `skald eval`, goes without a question, because a reload takes it away.

In the hierarchy an object somebody asks about has an empty violet ring. The cards wait in `cache/editor/<game>/proposals/`, also while the editor is closed. If you change something meanwhile and a card no longer fits, it stays there and says why. Whoever switches the review off while something waits is asked whether it is applied or dropped.

One thing asks in all three ways: an agent that deletes more than 20 objects in one task, or any file. A bar above the scene then says what, with *Show*, *Delete* and *Refuse*. `ask_before_large_delete = false` or another number for `large_delete` in `agents.toml` change that. The file lies in the folder of your settings, not in the project.

What reaches beyond the scenes asks as well, unless you chose *Off*: an agent that adds, updates or takes out [packages](packages.md), keeps a version or goes back to one, or builds the game. The bar says what, with *Show*, *Allow* and *Refuse*, and the card in *Review* lists the details, for example what a package brings and uses. After *Allow* the editor does it itself and says how it went. *Accept everything others changed* leaves these out, each one wants its own answer. This keeps you from being surprised, it is no lock: whoever writes your files directly, or works while no editor is open, asks nobody.

While an agent works, the top bar has a violet button with its name, and with a number if something waits for you. A click opens *Review*. A right click opens a menu: *Pause agents* refuses every change until you let them go on, the three ways from above, and *End the connection* for a single one. Agents see what you select and what you change, and are told about it with their next command. If you changed a value an agent has not seen yet, its command does not overwrite it. It can also select something for you or show it to you, but not while you type or drag: then you get a note.

Every step in *History* that is not yours carries a name, in all three ways: that of the agent, *Another program* for a file that was changed without a command (not for what you start in the editor yourself, such as going back to a version), *An agent* for a command that named nobody. A right click takes back this step or its whole task, and leaves alone what came after it. [Agents](agents.md#who-did-it) says how an agent gets its name. A note with a robot in the picture names files that somebody else changed. What you save yourself, or let the editor make, is not told.

**Ctrl+Z takes back what you did last**, not what an agent did last. The steps of the agent stay and stand before yours in *History*. Ctrl+Y does yours again, also if an agent changed something meanwhile. If somebody changed the same value after you, the editor asks: *Take back anyway* returns to the value from before your step, *Leave that alone* takes back only the rest of the step. What an agent did you take back in *Review* or in *History*, where a click still goes to any moment, with everything that came after it.

All live commands work against a running editor, too (`skald look`, `change`, `scene set`, `eval`, …), see [agents](agents.md).

## First steps

The start page (click the raven at the top left) shows the scenes of the game with a picture and the keys of the first hour. *First steps* starts a tour of a few minutes: fly, select, move, change a value, undo, play. It waits until you have done each step. *Skip* goes on without it, *End* closes the tour.

F1 explains whatever is selected, in the manual inside the editor. The question mark next to a field opens the paragraph about that field.

## Working in the picture

| Do | With |
|---|---|
| fly | hold the right mouse button, then W A S D, Q and E for down and up, Shift is faster, the wheel changes the speed |
| orbit, pan, zoom | Alt + left mouse button, middle mouse button, wheel |
| look at the selection, follow it | F, Shift+F |
| views from the side | a click on an axis of the compass at the top right, or Alt+J top, Alt+H front, Alt+K right. The middle of the compass or Alt+G goes back to perspective |
| remember a camera, return to it | Ctrl+Alt+1 to 9, 1 to 9 |
| select | click, Ctrl + click adds, drag a frame for several |
| move, rotate, scale | W, E, R, or Y for all three at once |
| move the picture, stretch a rectangle | Q for the hand. T for the rectangle: drag its sides and corners, the opposite side stays where it is, Shift keeps the proportions |
| handles at the pivot or in the middle, axes of the world or of the thing | Z, X |
| snap | `\` or G, or hold Ctrl for the opposite. Ctrl+[ and Ctrl+] make the grid finer and coarser, Ctrl+`\` pushes what is selected to the grid. Hold V while moving to snap corner to corner, also to the middle of an edge or of a side |
| snap to neighbours | Shift+G: while moving along the axes of the world, sides and middles of things nearby attract, flush or side by side. With Alt the copy also joins its original. Ctrl lets go |
| drag one point | things made of points show them as small squares: the ends of a rope, the pivot of a joint, wheels, fastenings of a cloth, the course of a river, the edges of a scatter, the target of a lamp or camera, the direction of a lamp or a [decal](transparency.md#decal), the points of a road, a river or a [race track](#landscapes-and-tracks). Shift moves up and down, V jumps to a corner. On a course, Alt + drag adds a point and a double click removes one |
| slide along surfaces | drag the dot in the middle of the arrows. With Shift, the thing leans with the slope. Decals always lie flat on the surface, with Shift they keep their direction. Snapping stays on the surface, on walls too |
| stick on blood, moss, cracks, signs | drag a material with `decal` from *Files* onto any surface, or **Object** › **Decal on the surface ahead**. The box shows what receives it, the arrow where it is thrown, the green line where the top of the picture is |
| copy | hold Alt when you grab a handle |
| set down on the ground | End |
| bring it to the middle of the view, align it with the view | Ctrl+Alt+F, Ctrl+Shift+F |
| hide, lock, group | H, L, Ctrl+Shift+G or Ctrl+G |
| an empty object, an empty child | Ctrl+Shift+N, Alt+Shift+N |
| show only the selection, show everything again | Shift+H, Ctrl+H |
| open a prefab where it stands, leave it | P or a double click, Escape |
| find anything | Ctrl+K |
| find a text in all files | Ctrl+Shift+F, except in the picture |

Whoever knows Unity knows these keys. *Settings* › *Shortcuts* changes them, see [Shortcuts](#shortcuts).

Ctrl+K searches commands, things of the scene, models, materials, sounds, settings, files and the manual at once. Tab stays with one of these. Escape closes it, as it closes every menu.

Filters leave only what they fit, and they can stand beside words: `lamp has:light -tag:night`.

| Filter | Fits |
|---|---|
| `kind:light` | things of this kind, also models, sounds, … of the game |
| `has:light.power` | things that have this key |
| `model:pine`, `prefab:hut`, `tag:tree`, `group:hall`, `name:gate` | what is made of it, marked with it, inside of it, called like it |
| `file:harbour` | things and files with this in the path |
| `is:selected`, `is:hidden`, `is:locked`, `is:changed` | the state in the editor. *Changed* is what is not saved yet |
| `by:agent`, `by:claude`, `by:file` | what an agent, this agent or another program changed and nobody has looked at yet. With the review off, everything they changed since you opened the game |

The same filter twice means *or*, two different ones mean *and*, a minus means *not*. The star keeps a search, and it stands there again when the field is empty.

Commands can be written with their values, and Enter runs them: `edit undo --count 3`. While something is missing or wrong, the line says what. `selected` stands for the things that are selected.

The panel *Find* looks through the lines of all scenes, prefabs, scripts, dialogues, tables and shaders of the game, also those not saved yet. A click selects the thing the line belongs to, in another scene after opening that one, or opens the panel for this kind of file. Scripts open in the panel [*Scripts*](#scripts) at the line, shaders in [*Shaders*](#shaders). A text in quotes finds only what has exactly this name, `"altar"` also finds `'altar'` in a script but not `altar_2`. *Find where its name is used* in the menu of a thing and *Find it in all files* in that of *Files* do this for you.

The menu above the picture switches between the finished picture, light only, base colour, normals, roughness, occlusion, distance and clusters.

The menu *Object* begins with *Empty object* and *Empty child*, under *New file* are scripts, materials, quests and everything else that is a file of its own. *3D object* puts a [simple shape](#simple-shapes) into the scene. The rest makes what is no model: lights, fire, mist, wind, triggers, rooms, water, a scatter, joints, ropes, cloth and wheels. It appears where the camera looks. Joints and ropes connect the two things you selected (first what it hangs from, then what moves), wheels go under the selected thing, a scatter uses the selected models. *Shaders of the game* adds a [`[[screen]]` or `[[compute]]`](shaders.md#the-whole-picture) with a shader from `shaders/` that the scene does not use yet; it stands at the top of the hierarchy, with a field for each of its values. Signs in the picture stand for what has no model, a click on one selects it.

Ropes, cloth, wheels and volumes follow every change while you edit. During play, wind and other volumes and the values of vehicles can be changed too, the rest counts from the next start.

Drag a model, prefab, character, effect or, in a [2D scene](#2d-scenes), a sprite from the panel *Files* into the picture: it already stands there while you drag, on the surface under the mouse. Hold Shift to align it with the slope. A material goes onto the thing under the mouse.

Drop a model (`.glb`, `.gltf`, `.vrm`, `.fbx`, `.usdz`, `.usd`, `.obj`), a motion (`.bvh`, `.vrma`) or a whole folder from the file manager into the window, or choose it with *File, Import models …* (Ctrl+Shift+I). There you can also give the options of [`skald import`](cli.md#skald-import-file), such as `--scale 0.01`. The model appears in *Files*, what was taken and what not stands in the console. Import a changed file again in the same way: your own changes to its materials [stay](importing.md#importing-again).

*Object, New model from stock …* makes a barrel, a fence, a hut or a tree without a file from elsewhere: choose the kind, how old it is and how large. It stands where the camera looks, and *Files* has its prefab for more of them. It is the same as [`skald model new`](models.md). *Object, Figure to play* does the same with a [figure that walks](models.md#a-figure-to-play): press F5 and steer it.

*Show what looks like it* in the menu of a picture, or `like:pine` in the search field, orders them by appearance: colour, brightness and outline of the pictures. What has no picture yet stands at the end.

## Files

The panel *Files* at the bottom holds everything the game is made of. On the left are the kinds of things with their number, searches you kept, and the folders of the game. On the right are the pictures. What another program, an agent or Git changes appears there by itself.

| | |
|---|---|
| click, Ctrl + click, Shift + click | choose one, one more, everything between |
| double click | open the folder, the scene or the file. A thing goes into the picture |
| drag into the picture or onto a field | place it or use it |
| drag onto a folder, on the left or in the path above the pictures | move it |
| drag from the hierarchy onto the folder `prefabs` | make a prefab. A copy of it stands in the scene from then on. An `[[object]]` takes along everything below it, so choose one |
| `fern` in the search field | names. In a folder only what is below it |
| `file:rooms/` in the search field | whole paths |
| the star beside the search field | keep this search |

Moving and renaming changes everything that names the file: scenes, prefabs, scripts, materials and settings, all of it or nothing. If something names it, a window shows every place first, as under [Names](#names). What belongs together goes together: the pictures of a texture, a sprite with its text, a scene with its folder and script. If a script puts a name together, such as `"rock" .. n`, the editor cannot know what it means. The window names that line, and you decide. The script of a component in `scripts/components` gives the component its name, so renaming it changes the key in every object that has it.

Models, prefabs, scripts, sprites, tiles and materials may lie in folders of their own. The folder is part of the name: `models/old/rock.skraw` is the model `old/rock`. The engine finds textures and most other things only directly in their folder, `textures/rock_base.png` and not `textures/old/rock_base.png`. The editor says so while you drag. A [scene in a folder](scene-format.md#scenes-in-folders) cannot be moved or renamed here yet: move the file yourself and write the new name wherever the scene is named.

What the [packages](packages.md) of the game bring stands among the other things, with the name of its package on the picture. You drag it into the scene like your own, and the script of a component onto an object. *Packages*, below the folders on the left, lists the packages that `game.toml` names. A click on one shows everything in it: models, prefabs, materials, effects and sounds, then its scripts and other files. Nothing in a package is renamed, moved or deleted here, and a double click opens its texts in the program you use for them, for reading. To change a package, run `skald package own` first. If the game has a thing of the same name, only that of the game is shown, because [it counts first](packages.md#which-file-counts). *Change it* on an effect of a package makes a copy in your game.

## Several scenes

The tabs above the picture are the open scenes. The plus opens another one, *File* › *New scene* (Ctrl+N) makes one with a camera, a lamp and its script. Ctrl+Tab switches, Ctrl+W or the middle mouse button closes. Every scene keeps its camera, its selection and what is not saved yet. An orange dot marks unsaved ones, Ctrl+S saves them all. Undo is one history for all of them, because scenes share prefabs and materials.

A right click on a tab renames, copies or deletes the scene.

## Objects

A scene made of objects shows them as a tree, each below its parent. Scenes in the older form keep the list by folders described under [Finding things](#finding-things-in-a-long-scene) until `skald upgrade --objects` has turned them into objects.

The menu *Object*, *Add* above the tree, *Blocks* and `skald place` make objects, also in an empty scene. Only a scene that already has things in the older form gets more of those, because one file cannot have both.

![The editor with a cart selected: barrel, crate and lantern stand below it in the hierarchy, the inspector shows its components Place, Model, Look, Body and Collider](../media/site/editor-objects.webp)

### The tree

| Do | With |
|---|---|
| make an empty object, an empty child | Ctrl+Shift+N, Alt+Shift+N |
| put a cube, a sphere, a ramp into the scene, or below an object | *Object* › *3D object*, or a right click on free space or on the object |
| put the selection below a new object | Ctrl+Shift+G or Ctrl+G |
| paste below the selected object | Ctrl+Shift+V |
| give it another parent | drag it onto the parent. It stays where it stands, with Alt it keeps its numbers instead |
| change the order | drag it between two rows |
| copy with everything below, delete, rename | Ctrl+D, Delete, F2 |
| switch it off | the check mark at the right end of the row: not drawn, no light, no sound, no script, the same for everything below |
| hide or lock it only in the editor | the eye and the lock, also for a single part of a prefab |
| make a prefab | *Make a prefab …* in its menu, a copy of the new prefab takes its place |
| make a variant of a prefab | *Make a variant …* in the menu of a copy, or of the prefab in the library. The new prefab starts the same, follows the first one, and keeps only what you change in it |
| put something from the library below an object | drag it onto the row |
| fold | the arrow in front, or the left and right arrow keys |

A diamond and a name behind an object say which prefab it is made from. Its parts stand below it, and a click selects one: what you change there belongs only to this copy. A dot marks what is other than in the prefab. In the picture a click takes the whole copy, a double click goes one level deeper, and P opens the prefab itself.

While the game runs, *Made by scripts* at the end, closed at first, lists what is in no file. *Keep in the scene* in its menu writes one of them into the scene as it is at this moment: its place and every value of its components that is not the usual one, with everything below it. What came from a prefab becomes a copy of this prefab with the values that differ. In the running game it stays the same object, from then on it is one of the scene. The values of your own components go along, also those a script changed: a field that holds an object gets its path. So do the parts of a prefab copy: what is other than in the prefab, what is gone and what hangs below them. If something cannot stand in a file, a message names it: variables that are not in `component({ … })`, functions, parts without a name, joints to objects outside.

The search knows, besides words: `has:light` for a component, `tag:`, `model:`, `prefab:`, `name:`, `file:`, and `is:changed`, `is:copy`, `is:off`, `is:selected`, `is:hidden`, `is:locked`, `is:agent`, and `by:` for who changed it. A minus in front turns it around. What fits is shown with everything above it.

### The inspector

At the top are the check mark, the name and what the object belongs to, `in taxi (car)`. *Place* counts from the parent, the button next to it switches to the numbers in the world. Then every component has a section with all its fields, those of the engine and those of your scripts alike: the kind of a field, its range and its help come from the component itself. The check mark in the title switches one component off, the bin removes it.

A section shows the fields that are set and the ones most people need, under names in plain words. *12 more* at its end opens the rest, and the filter at the top finds every field, by its name and by the key in the file. The mouse over a name shows that key.

Where the inspector is narrower than about 330 points, three or four numbers, curves and gradients stand under their name instead of beside it. A number that still does not fit loses its unit first and then its last digits. The mouse over it shows all of them, and what is stored stays exact.

| In a row | |
|---|---|
| bright title | the value stands in the file, a grey one is the default |
| bar on the left, value in brackets | other than the prefab, which says what is in the brackets |
| arrow on the right | back to the prefab or to the default |
| right click | apply this value to the prefab, copy it, paste what you copied elsewhere |
| *not set* | there is no value, a click gives one |

A field for an object takes one that you drag there from the tree, the crosshairs next to it open a list. With several objects selected you see the components they share. A dash means different values, a number you drag moves all of them by the same amount, and `+1` or `*2` in a field reckons with each.

*Add component* at the bottom lists what an object can have, with a search. In a 2D scene it offers only what does something there, and a word in its search finds the rest. Some need something first, a model its file, and ask for it. *New script …* there writes a script for a component of your own, adds it and opens it. A script dragged from the files onto an object does the same as choosing it in the list. So does *Object* › *Component* at the top.

A copy of a prefab that differs from it has one more line at the very bottom: *3 differences* lists them, each can be applied to the prefab or taken back. *Apply all* gives them to the prefab and with it to every copy, *Take all back* makes this copy like the prefab again.

All of it goes through the commands of `skald object`, and the history shows them in those words. Each is one step for Ctrl+Z, also one that you dragged for a while.

## Names

Scenes, scripts, materials and prefabs are used by their name: a door names the scene behind it, a wall its material, a script another one. *Rename*, *Make a copy* and *Delete* change the files and everything that names them in one step:

| What | Where |
|---|---|
| scene | right click on its tab or in the panel *Project*, or the menu *File*. Its folder `scenes/<name>/` and its script go along |
| script | right click in the panel *Scripts* or *Files* |
| material | right click in the panel *Files*, for those of the game |
| prefab, model, sound, texture and every other file, folders too | right click in the panel *Files*, see [Files](#files) |

A window asks for the new name and lists every place that names the old one, with file and line. Places where the name certainly means this thing are ticked. In a script the same word can mean something else: look at the line beside it, and tick what shall change. A name with a folder moves the file, `ui/hud` makes `scripts/hud.luau` into `scripts/ui/hud.luau`.

The example scenes of [packages](packages.md) can be opened and played, but not changed, renamed or deleted here. A copy belongs to the game.

*Delete* asks what stands in for the thing where it is named. Without a replacement the places stay as they are, and the console and `skald check` report them.

Deleted files go to `cache/editor/<game>/trash/`, into a folder per deletion with the same paths inside. Nothing empties it, delete it by hand when you need the space.

The files are written at once, so the game on the disk is never half renamed. Ctrl+Z takes all of it back, deleted files too, and writes again.

Three things to know:

- A material that a model of the game carries in itself keeps its name, because the name stands in the model. Make a copy with the new name, or rename it where the model was made and import it again.
- Saves of players name the scene they were made in. Once a game is out, keep the names of its scenes, an older [save](saving.md) does not find a renamed one.
- A name that a script puts together, `"wall_" .. n`, cannot be found. Afterwards `skald check` opens every scene once.

## Scripts

The panel *Scripts* shows the scripts of the game: those of scenes, shared ones for `require`, [building blocks](building-blocks.md) in `scripts/parts/` and test players in `bots/`. It is meant for reading and for small changes: line numbers, colours, words that are completed, search in the text, a new line begins where the last one did. *Object* › *New file* › *New script …* asks for a name and begins with something that runs, `parts/lamp` with a building block.

While you type, a list shows what fits here, below it what the chosen word takes and one sentence about it:

| Type this | And see |
|---|---|
| `world:`, `hero.`, `self.object.` | What the engine offers there. `hero` is known from `local hero = world:find("hero")`, `e` from `on("hit", function(e)` |
| `self.` in a [component](objects.md) | Its fields with the comments behind them, and what the script itself puts into `self` |
| the first two letters of a word | Names of this script that count here, then those of the engine |
| `require("`, `on("`, `hero:get("` | Modules and scripts, events, components |
| `health.` after `local health = require("skald/health")` | The functions of this module. The same for your own scripts and for packages |

The up and down arrows choose, Tab or Enter takes the word, so does a click. Esc closes the list, Ctrl+Space opens it anywhere. If the word is already there as it should be, Enter begins a new line as always. Nothing opens in comments, in texts without a meaning and where you invent a name. Behind an opening bracket stands what the function takes, the argument you are at is bright.

A mistake in writing is marked in red a moment after you stop typing. What the game reports while it plays is marked too, until you change the text. Everything that names a line of a script leads here: the console, the message in the picture, *Find*, a failed test. Undo is the one of the editor, so a change in a script and one in the scene come back in order.

What is not saved yet has a dot. The script of the open scene plays as you see it here. `data()` sees unsaved text as well. What it fetches with `require` is read from the disk, so save first, a message at the start of playing says which ones are meant. A running game takes over a saved script at once. The fields that a [component](objects.md) declares stand in the *Inspector* as soon as it is saved.

Click left of a line number, and the game stops there while it plays: with the values of all variables, line by line if you like. [Stopping a script](debugging.md#in-the-editor) shows how.

For longer work the arrow at the top right opens the file in your own text editor: Visual Studio Code if it is installed, otherwise the program your system uses for such files. The row *Text editor* in *Edit* › *Settings and shortcuts* takes another one. Both can be open, what is saved there appears here.

## Console

Everything the engine, the scripts and the editor report. A click on a place such as `scripts/start.luau:12` opens it.

- The numbers of errors, warnings and infos are buttons that hide and show them.
- *Everybody* shows only the messages of the scripts, of Skald itself or of what you typed.
- The stack puts equal messages into one line with a count, the last one stays.
- The pause sign stops the game at the first error, so that you can look at it as it was.
- The messages of scripts stay when you stop playing. Playing again begins without them, so what stands there then is new.

The line at the bottom runs Luau in the world you see: `return world:find('hero').pos`.

While you play, the last error also stands in one line at the bottom of the picture. A click on it opens the script at that line and gives you the mouse back, the cross hides it. It goes by itself when you save a script.

## Building by hand

**Several things at once**: the inspector changes everything selected. Where they differ, a slider shows a stroke for each and the range, and dragging keeps the differences. If the selection has things of several kinds, the row at the top chooses one kind, or *All* for what they have in common, such as their place. Every field of a number can reckon, for one thing or for many:

| Type | |
|---|---|
| `2.5` | all get this value |
| `*1.5`, `/2`, `+0.3`, `-=0.3` | each from its own value. `-0.3` alone is a negative number |
| `(x + 1) / 2` | `x` is the old value |
| `0.8..1.2` | each a random one from this range |
| `0->10` | equal steps from the first to the last, in the order you selected them |

Tab goes to the next field, from the third number of a place to the first number of the turn below it, Shift+Tab goes back.

**Switches and signals**: *Needs* of a door, a clip, a mover or something that hurts has an arrow with everything the scene can offer: its switches, triggers and doors, and its signals. A tick takes one. *New signal* makes a [signal](scene-format.md#keys-above-the-first-table) that exists from the start of the scene and is off, until a script says `signal("paid", true)`. A name that nothing has gets a warning sign, a click on it makes the name a signal.

A right click on the name of a field copies its value or everything set in that section, and pastes it into whatever is selected next, as far as it has these fields.

**Solid things**: the plus at *Collider* in the inspector puts a box around the model. *Shape* changes it, and the size follows: `mesh` takes the triangles of the model, right for stairs, rocks and buildings, `hull` a simple shell around it for what lies loose. What moves by itself also needs a *Mass*, see [physics](physics.md#loose-bodies).

**Arrange** (menu *Edit → Arrange*) lines several things up, gives them equal gaps, stacks them or turns each of them at random. It works with the real outline of the models, and the thing selected last stays where it is.

**Brush** (B) spreads models over whatever lies below it, terrain or things. Drag models into its box from *Files*, or press B with something selected. Shift erases, Ctrl + wheel changes the radius. With other models the distance follows their width, then it is yours to change. A stroke is one step for undo. It writes rows into a `[[place]]` in the group `Painted`, with the columns `model x y z yaw pitch roll scale variation`. The eraser takes only the models of the brush, or everything painted if the brush is empty.

**Blocks** (the wall in the row of tools, N with the keys of *Skald until 0.2*) are for the first rough version of a place: drag the floor plan, let go, move for the height, click. A line becomes a wall. Box, ramp, stairs, cylinder, sphere, cone, walls with a door or a window, arch. Ramps and stairs rise the way you drag. They are ordinary models, one metre large and sized with `scale`, with a grid of one metre as material `block`. The editor writes a form to `models/block_….skraw` when you first use it.

**Landscape** (the mountains in the row of tools, L with the keys of *Skald until 0.2*) shapes the land of a scene: raise and dig, even out, smooth, paint one of its grounds, make plants thicker or thinner, all of them or one kind. Shift does the opposite, Ctrl + wheel changes the radius, holding still goes on raising. A net shows the new form while you drag. The land is computed again when you let go, and the stroke is one step for undo. It becomes lines `x z radius amount` in a layer `strokes` at the end of `lands/<name>.toml`, or in the last one if that does the same. See [Strokes](land.md#strokes).

**Measure** (M): click points to see lengths, height differences and angles. Corners attract the mouse, Ctrl switches that off. With Shift the last line is also split into floor and height.

**Prefabs** (menu *Edit → Make a prefab*) are groups that stand in several places. The inspector lists the parts of the selected copy. Click one, or click a second time in the picture. *Only this copy* writes the difference into this `[[prefab]]` as `set.<part>.<key>`, *All copies* changes the file of the prefab, and every copy in every scene follows. The arrow behind a changed value brings back what the prefab says. The eye leaves a part out of this copy. A part that is itself a prefab opens in the same way, as deep as they are nested.

To build on the prefab itself, open it where it stands: P, a double click on a copy, or *Open a copy in the scene* in its menu in *Files*. The picture stays the whole scene, but the hierarchy shows only the parts, and every tool works on them: move, copy, delete, drag in new ones, brush, blocks, lights, ropes. All of it goes into the file of the prefab, and every copy follows. Numbers and the grid count from the zero point of the prefab, along its axes. The line above the picture says how many copies change, and warns if this one says something else itself. Escape leads back out, one level at a time, as does a double click beside it. What you copy inside and paste outside, or the other way round, stays where it was in the world.

### Simple shapes

*Object* › *3D object* puts a **Cube**, **Sphere**, **Cylinder**, **Capsule**, **Plane** or **Ramp** where the camera looks: on what is there, otherwise on height 0. A right click on free space in the hierarchy has the same list, a right click on an object puts the shape below that object.

| Shape | Size with `scale = 1` | Collider |
|---|---|---|
| Cube | 1 × 1 × 1 m | `box` |
| Sphere | 1 m across | `sphere` |
| Cylinder | 1 m across, 1 m high | `cylinder` |
| Capsule | 1 m across, 2 m high | `capsule` |
| Plane | 10 × 10 m, 10 cm thick, its surface at the zero point | `box` |
| Ramp | 1 × 1 × 1 m, rises away from you (−z) | `hull` |

They need no download and are ordinary objects with a model and a collider. All but the plane have their zero point at the foot, so `pos` says where they stand. Size them with `scale`, also differently along each axis: the grid of the material stays one metre large and does not stretch. Colliders follow, except that `sphere`, `cylinder` and `capsule` stay round: they take the larger side, so give an egg or an oval pillar the collider `hull`. Drag another material onto a shape to change how it looks, change `block` in `materials.toml` to change all of them. What should fall or roll also needs a *Body*, see [physics](physics.md#loose-bodies). From the command line: `skald object shape cube pos=0;0;4 scale=2;1;3`.

The forms and their material are those of *Blocks*, so both fit together.

## Light

*Environment* has the sun, the sky, fog and weather. *Lamps* lists all lamps of the scene: colour, power, how far each one reaches, how many things stand within that range, and whether it throws a shadow. The one that reaches the most things stands at the top. A click selects it. *Light only* in the menu *View* shows the picture without colours, so that you see what the light does.

## Finding things in a long scene

The hierarchy orders by group, by file or by kind. Things without a name show what tells them apart: power and colour of a light, the place, the number of rows. The search takes words and keys, all have to fit. The funnel next to it writes the same words for you.

| Type | To see |
|---|---|
| `lamp` | everything with this word in name, model, tag or group |
| `kind:light` | one kind: `model`, `character`, `light`, `fire`, `wall` (only a collider), `place`, `prefab`, `scatter`, `water`, `mist`, `zone`, `decal`, `volume`, `indoor`, `joint`, `rope`, `cloth`, `vehicle`, `land`, `track`, `layer`, `spline`, `region`, `map`. Two of them mean either |
| `tag:rock`, `model:fir`, `group:hall`, `file:north`, `name:gate` | what it belongs to |
| `has:sway`, `has:light.shadow` | things that have this key in their file |
| `is:selected`, `is:hidden`, `is:locked`, `is:agent` | state in the editor. `agent` was changed by others and not looked at yet |
| `by:agent`, `by:claude`, `by:file` | changed by an agent, by the one of this name, by another program |
| `-tag:rock` | everything else |

A click on a folder selects everything in it, also what the search found.

## Landscapes and tracks

A scene with a [`land`](land.md) or a [`track`](racing.md) brings their files along. The hierarchy shows them in the folders *Land* and *Track*: layers, lines, caves, grounds, growth and regions, kerbs, barriers and run-offs. Select one to change it in the inspector. A layer shows only the keys its kind knows, and another kind drops those it does not know. *Where* adds the conditions under which something counts. Undo, saving and changes from outside work as for the scene itself.

What is selected shows its outline and its points in the picture. Signs mark roads, rivers, lakes, caves and regions, a click on the asphalt of a race track selects the track.

| Do | With |
|---|---|
| bend a road, path, valley, cliff or race track | drag its points. They stay on the ground until you lift one with Shift, then it has a height of its own. Only the numbers of that point change in the text |
| make it longer | Alt + drag a point: a new one with the same width follows it. A double click removes one |
| lead a river | drag its spring, its mouth and the places it passes (`via`). The blue line is the course it has found |
| size a mountain, plateau, lake or region | drag *Radius*, or the corners of an `area` |
| move start and finish | select the track, drag *Start line*. The boxes are the places of the `[grid]` |
| lay a kerb, a wall or a run-off along a stretch | drag *Begins* and *Ends* along the road |
| add a road, path, river, lake, mountain, valley, cliff, cave, region | **Object** › **Landscape**. It appears across the view, a road looks like the last one of its kind |
| add a kerb, a wall, gravel | **Object** › **Race track**, while you look at the road |

A landscape is computed as a whole. If that takes longer than a moment, the picture waits until you let go, and the outline shows until then what it will become. The asphalt of a track is laid anew a few seconds after a change, the cars drive on the new line at once.

## Cutscenes

The panel *Sequence* shows a file of `cutscenes/` as a timeline: the camera with its shots and keys above, tracks for fades, lens and environment below. See [cutscenes](cutscenes.md) for what a file can contain. The panel edits the same keys, comments stay.

| Do | With |
|---|---|
| preview | Space. Click or drag in the ruler to go to a time |
| look through its camera, or fly freely beside it | the camera button. Its path is drawn in the picture |
| set a key from the view you have now | K. Fly somewhere, set the time, press K |
| move keys and shots, change their length | drag them, or the right edge of a shot. They snap to seconds, other keys and the cursor |
| delete what is chosen | Backspace |
| add a shot, a flight, a dolly, orbit, crane, … | the plus, or the right mouse button in the row |

The preview shows the camera, fades, lens and environment. Actors, moods, spoken lines and the shaking of a hand-held camera belong to the running game: the button with the game controller plays the cutscene there.

The film reel renders the cutscene as `cache/film/<name>.mp4`, picture by picture, with characters, moods and sound, while you go on working. It is the same as [`skald film`](cli.md#skald-film---to-secs) and needs ffmpeg.

## The story

The panel *Story* shows the texts of [dialogue](dialogue.md) and [quests](quests.md).

**Conversations.** Each node is a box: what is said, the answers in orange, conditions, and a line to every node it leads to. Where the boxes stand is worked out by the editor, the file knows nothing of it. Click a box to change its text on the right. The text is checked while you type and reaches the game when you leave the field or press Ctrl+Enter. *Rename* changes every jump in the file. A darker box like `camp/start` is a node of another file, double click goes there. A red box is a jump to a node that does not exist.

**Quests.** From the beginning over the steps to the end, with the condition of each. Click a step to change its fields. A dashed line is a way that is only sometimes taken.

**Facts.** Every fact of `facts.toml` with its first value and its note. The magnifying glass lists where it is used.

In the running game, the node that is speaking and the active step are green, what has been visited has a green edge, and a second column shows what the facts are now. Changing that column changes only the running game. The play button starts a conversation at the chosen node.

## Materials

The panel *Material* shows one [material](scene-format.md#materials) on a sphere that turns with the mouse. Choose it above, click one of the materials of the selected things, or right click it in *Files* and take *Change it*. The game in the picture shows every change at once.

Base layer, second layer and fine structure are closed groups. The plus next to a missing one adds it. Below them, *Layers on top* holds up to eight [further layers](materials.md#layers), the topmost first. Each has a texture and up to four conditions: `Height above the ground 0.9 m → 0.1 m` puts moss on the foot of a wall. The arrows change their order.

The line under the preview says how many things of the scene use the material and selects them. *Object → New file → New material* and the copy button make a new one. *Object → New file → New material from stock …* makes brick, planks, gravel or rust from [rules](materials.md#surfaces-in-stock), with a picture that follows how worn it is, and opens it here. *Put it on the selection* or a drag from *Files* onto a thing puts it on.

## Shaders

The panel *Shaders* is a workbench for [shaders of your own](shaders.md): on the left all of the game and its packages, in the middle the text, on the right a picture and the values. The plus (*Object → New file → New shader …*) begins with a template for a surface, a decal, water, particles, the whole picture or the light, each draws something at once. Below them are the [finished ones to take along](first-shader.md#ready-to-take-along).

While you write, the shader is compiled in the background as soon as you pause. If it is fine, the scene and the picture show it, saved or not. If not, everything keeps the last working state, the line turns red, and a click on the message leads there. Messages in the console lead there too. Undo works as everywhere, one step for each time you write.

**The picture** shows a surface on a ball, a cube, the ground or the thing you select in the scene, with its own textures. A decal lies on the ground, water has something in it, a step over the picture or a light gets a small scene, particles fly. The mouse turns it. The clock stops when the mouse has been away for a few seconds, so that the graphics card can rest.

**The values** are those of `struct Values`. A comment such as `// how wet it is, 0 to 1` gives a value its limits, *colour* in it makes a colour field. They are for trying out first: the arrow goes back, the disk writes them into the shader as its defaults. *Try it out* above the picture is a choice: take a material, a water or a step that uses the shader, and you change its values instead.

**Use it** takes the values along:

| | |
|---|---|
| *On the selected things* | Each of their materials gets a variant with the shader and keeps its textures. Other things with the same material stay as they are |
| *As a new material*, *On the material …* | In `materials.toml`. What the shader needs, such as `veil`, `decal` or `reach`, is filled in |
| *On the selected water*, *At … of the effect …* | `shader` and `values` at the `[[water]]` or at a source of the open effect |
| *Over the picture*, *As the light*, *Let it compute* | A `[[screen]]` or `[[compute]]` of the scene |
| *Copy the line for a script* | For [trails and bolts](shaders.md#ribbons) |

What the head of a shader shows as an example is where the filled in keys come from: indented lines such as `//     [ice]` and `//     veil = { opacity = 0.5 }`. Shaders of a package can be read here but not changed. Shaders for [2D](2d.md#effects) have no picture here, a 2D scene shows them once they are saved. A right click in the list deletes one of the game, undo brings it back.

### Nodes

*Object → New file → New shader with nodes …* begins a surface that is drawn as boxes with lines instead of typed. Drag from a box onto a line of another one to connect them, click a box to change its numbers on the right, *Add a node* makes more. Every change writes the text of the shader anew, so the picture, the values and everything else on this page work as they do for typed ones. *Text* shows it. When the nodes are not enough, the page with lines beside *Add a node* throws them away and leaves you the text to write on.

| Node | Gives | From |
|---|---|---|
| `value`, `color` | A line of `struct Values`: materials, scenes and scripts can set it | `value`, `note`, for a number the limits `from` and `to` |
| `texture` | `color`, `height`, `rough` of a texture set that the material names | `size` in metres |
| `time` | Seconds | `speed` |
| `place` | `local`, `world`, `height`, `up`, `distance`, `random` | |
| `noise`, `clouds` | Patches, 0 to 1 | `at`, `scale` per metre |
| `cells` | `middle`, `edge`: distances in a pattern of stones | `at`, `scale` |
| `stripes` | 0 to 1 and back | `at`, `scale` |
| `rim` | 1 at the edge of the thing, also called Fresnel | `power` |
| `mix` | A colour between two | `a`, `b`, `by` |
| `math` | One number or colour out of two | `a`, `b`, `op`: `add`, `subtract`, `multiply`, `divide`, `smaller`, `larger`, `power` |
| `range` | 0 up to `from`, 1 beyond `to` | `x`, `from`, `to` |
| `surface` | What is drawn, there is exactly one | `color`, `rough`, `metal`, `glow`, `opacity`, `hole`, `push` |

What `surface` does not name stays as the material says. A colour that goes into a number becomes its brightness, a number that goes into a colour becomes a grey. Decals, water, particles and steps over the picture have no nodes, write those as text.

The nodes are in `shaders/<name>.nodes.toml`, where they stand in the picture follows from their lines:

```toml
[[node]]
name = "surface"
kind = "surface"
color = "wood.color"   # result of another node
rough = 0.6            # or a number, or three for a colour

[[node]]
name = "wood"
kind = "texture"
size = 2
```

The engine only reads `shaders/<name>.slang` beside it, and only the editor writes that one. Whoever changes the nodes in a text editor opens the panel afterwards and takes *Write it now*. The same goes for changes in the text: the next change to a node replaces them.

## Effects

The panel *Effects* shows one [effect](effects.md) while it runs. Choose it above, or right click it in *Files* or in a field and take *Change it*. Under the preview are pause, start again, slow motion, and a button that sets it off in the scene where the camera looks. What ends on its own starts again after a moment. The mouse turns the picture, the wheel moves closer.

Below are the parts of the effect: sources of particles, smoke computed in advance, shock wave, light, sound. A click shows the fields of a part, the eye leaves only this one in the preview. *Add* begins with smoke, dust, embers, sparks, flames, drops, leaves and more that look right at once. Size and colour over the life are curves and gradients to drag.

An effect of the engine can be looked at, *Change it for this game* writes it to `effects/` of the game, where it takes the place of the original. Things of the scene that have the effect show every change at once, so do their copies.

The library holds everything that `skald effect list` names, such as explosions, fire and dust, and what [packages](packages.md) of the game bring along. Choose one, press *Change it for this game*, and it is a file of your own. In another color or size it comes from [`skald effect new`](effects.md#make-your-own-from-one).

Drag an effect from the panel *Files* into the picture to place it, with Shift it points away from the surface. While you edit, wind, water and effects stand still, which spares the graphics card. *Moving wind, water and effects* in the menu of the eye lets them run all the time, *Set the effect off where the camera looks* shows one effect for a moment. A new file in `volumes/` is read when the game is opened again.

## Animation

The panel *Animation* opens a file from `anims/`. On the left are its clips, in the middle the character that uses them, below it the time line, on the right the fields.

Every diamond in the row *Poses* is one line `{ t = 0.2, hand_r = … }` of the clip. The rows below show in which of them each part of the body moves. A click on a diamond shows its numbers and puts the character into this pose. What a pose does not name appears pale, with the value that still holds from before. Drag a diamond to change its moment, in hundredths of a second, or freely with Alt. A double click into the row adds a pose there that changes nothing yet, so you can start from it.

*Markers* are the events of a clip. The script receives them, and `on`, `off` and `free` tell the combat module when a blade hurts and when the next action may begin. See [clips](motion.md).

Clips that show a piece of a recording have a bar instead of diamonds. Set where it begins and ends, whether left and right are swapped and which part of the body it moves. Animals have their own parts: neck, tail, four feet.

The character changes while you drag. The scene in the picture uses the new clip as well.

*shown by* chooses the character. The list has every character of the game; choosing one with another file opens that file. Drag the picture to look from another side, the wheel goes closer.

The buttons below the picture play the clip, go on by one picture or from pose to pose, and slow it down to a tenth. The arrows in a circle repeat it, the list beside them plays all clips of the file one after the other. Drag in the ruler of the time line to go through a clip by hand.

### Posing by hand

Clips made of poses have handles on the character: filled circles move a hand, a foot or the hips, rings turn the hips, belly, chest and head, a square at the tip of the weapon says where it points, small rings lift the elbows, turn the feet and move the knees outwards. Right is orange, left is blue. Drag with Shift to move something towards you and away, or to turn it around the line of sight. The change goes into the pose at the cursor. If there is none, a new one appears there. One drag is one step for undo.

Recordings and creatures without arms and legs have no handles.

| Button | Shows |
|---|---|
| Hand | The handles |
| Ghost | Outlines of the poses before (blue) and after (orange). Another click shows more of them, up to three on each side |
| Way | The ways of hands, feet and the tip of the weapon, with a dot at every pose, and in red the area the blade sweeps while it hits |
| Scales | Compares with another clip of the file: its outline in violet, and how far hands, feet, hips, head and weapon are apart. The arrow compares the same share of both clips instead of the same second, the columns put it beside the first as a second character |
| Sword | Weapon and body instead of the pose, see below |

The same buttons are commands, *Animation: …* in the command search.

### Markers and hits

A right click into the row *Markers* offers the usual names and the ones this file already uses. From `on` to `off` a red bar shows how long the blade hits. Drag the bar to move both together, drag one of its diamonds to begin or end it at another moment.

The sword button shows what the character holds and where it can be hit, both from `characters/<name>.toml`. Drag the weapon in the hand, turn it with the ring, and set with the two red squares where its edge begins and ends. The blue square says where the left hand grips. The green tubes are the parts that can be hit; the square on each one makes it thicker or thinner. On the right are the same values as numbers, and the bones each part lies between. See [characters](scene-format.md#characters).

## Movement

The panel *Movement* shows how a character gets around, a file from `moves/`, as boxes with arrows. A box is a state, an arrow is a way out of it with its condition. Click a box to choose its recordings, click an arrow to change when it is taken. Conditions are checked while you type.

A state that mixes recordings by speed and direction shows them as points on a field. Drag a point to say for which speed a recording is meant. While the game runs, the state of the character is lit and a dot on the field shows its present speed.

While the game runs, the right side also says why: what brought the character into this state, how long ago, which recording it plays and what would have been the next best, which clips and layers lie on top, and every way out with its condition. What a condition still lacks is red. Point at one to see the numbers it looks at. The way the character came is green in the graph. *Where it was before* keeps the last changes, which helps when a state only flashes by. The crosshair above the graph keeps the state of the character selected. It shows the selected character, or the first one that uses this file. `skald anim explain` gives the [same answer](moves.md#why-does-it-do-that) on the command line.

## Sound

*Mixer* shows one strip for every [bus](sound.md#busname-the-mixer). While the scene plays, the bars show the level and the line above them the peak. An orange bar at the edge is what a compressor or another bus takes away. A click on a strip opens its filters, its compressor and the list of buses it gives way to. Everything is written to `sound.toml` and heard at once.

*Sounds* lists the files in `sounds/`. The triangle plays one. *Set rules* says how loud it is, how much it varies and how far it carries.

*New sound from stock …* in this list and under *Object → New file* makes a step, a shot, a door, rain or a piece of music without a file from elsewhere. *Make it* writes the files and plays the sound. Change a value and press it again until it fits. It is the same as [`skald sound new`](making-sounds.md).

*In this scene* holds the [sources, ambiences and openings](sound.md#sound-in-a-scene) of the scene. A new source starts where the camera looks, a double click on a source takes the camera there. If nothing is chosen, the right side shows the room: echo, reverberation, what the ground sounds like.

## Keys and options

The panel *Keys and options* shows every action of the game with its keys and gamepad buttons, and writes [`input.toml`](settings.md#keys-inputtoml). Click a key and press the new one, or choose it from the list. The plus behind the last key adds another. Right of the list you change the label, the heading in the menu, and whether an action is held or has a strength. If an action of yours shares a key with another one, the key is red. The hint names the other action.

*Options* shows what the player finds in the menu, and writes [`settings.toml`](settings.md#a-games-own-options-settingstoml). The control in each row is the default in this game. The eye hides an option from the menu. *Object → New file → New option* adds one of your own, as a switch, a choice or a slider.

A running game keeps its keys and options until the next start.

## Menus and displays

A double click on a file in `screens/` opens the window *Screens*, *Object* › *New file* › *New screen …* makes a new one. On the left are the blocks of the [screen](screens.md), in the middle its picture, on the right the keys of the chosen block. The picture is made by the same code that draws it in the game, with the sample values of `[preview]`. It needs neither a running scene nor a graphics card.

![The window Screens: the blocks of the menu The stall as a list, beside it the menu with the button Buy bread for 2 selected, then the text, the function and the size of this button](../media/site/editor-menu.webp)

1. Choose the size at the top: a computer, a small laptop, a phone or two numbers of your own. The sun switches to a bright background. A small menu is shown from near, the button with the corners changes between that and the whole screen. The wheel zooms, the right mouse button moves the picture. On a small monitor the last button gives the window all the room, `Shift+Space` does the same.
2. A click in the picture chooses a block, so does a click in the list. *Screen*, the first row of the list, holds what counts for the whole screen: where it stands, whether it takes the keys, whether the game waits.
3. *Block* adds one: into the chosen block if it can hold others, otherwise behind it. A button with a text counts as full: take its text away to put an icon and words into it.
4. Drag a block to another place. In a row, a column or a grid a line shows where it will stand. In a stack it stands where you let go, and the outermost block moves the whole screen. The rows of the list can be dragged as well: onto the edge of a row the block goes before or behind it, onto the middle of a box into it. That also reaches boxes that are empty or lie under others. Drag the right edge, the lower edge or the corner to give it a size. Escape lets go without a change.
5. To put a block where no row leads, choose it and click *Place freely*, above its keys on the right or in the menu of the right mouse button. Nothing moves at first, and then it can be dragged anywhere in the picture. Who drags a block that stands in a row gets the same button below it. The block holds on to the nearest corner, side or the middle of the screen, so it stands right on other sizes too: choose some at the top and look. Its neighbours keep the gap it leaves, a click on the arrow behind `room` closes it. If the gap is too wide for a phone, close it [only on small screens](screens.md#a-gap-on-small-screens). *Back into the row* puts the block where it was. Blocks in a list, in a button and in a box that scrolls or cuts off do not have the button: place the box.
6. On the right write its words, choose its style and color, and name the function that a button runs, or choose with the sign beside it *What it does*: play again, begin a new game, go to the main menu or another scene, open the settings or another screen, quit. That needs no script. The braces before a choice let the script decide instead: write a name such as `{poor}`. The arrow behind a key takes the default again.

`Delete` deletes the chosen block with everything in it, `Ctrl+D` doubles it, `Alt+Up` and `Alt+Down` move it among its neighbours, `F2` or a double click in the list renames it. `Ctrl+C`, `Ctrl+X` and `Ctrl+V` copy, cut and paste it, also into another screen: into the chosen block if it has room, otherwise behind it. If the other screen has sample values, the pasted names get some too. The copied block is text as it stands in the file, so it can be pasted into a script editor or a chat as well. *Put into a new* in the menu of the right mouse button puts a row, a column or another box around the block: to set a sign beside a text, put the text into a row and drag the sign in. Each step can be taken back with `Ctrl+Z`. In a list the block that is repeated stands in the picture several times, a change counts for all of them.

Below the picture stands what is wrong: a text without enough room, a block outside of the screen, a style, a picture or an icon that the game does not have. A click on the line chooses the block. What a script draws, `custom` and `slot`, is a frame with the name of its function.

*Screen* also holds the *Sample values*: what the script would give, such as the number of coins. They are kept in `[preview]` of the file. A list shows each entry with its own fields: the plus adds one more like the last, the bin takes one away. A name you write in braces for the first time gets one by itself.

The hand at the top tries the screen: the mouse and the arrow keys choose, a click or Enter runs. Which function that would be, and what it gets, stands in the corner of the picture. This works for a display too. In the game only a screen with `modal = true` takes the mouse and the keys, and if one has buttons without it, a line at the lower edge of the picture says so. The button with the two letters chooses a language of the game, or one of two for trying: every text twice as long, or everything from right to left. Below them is the size of the letters that a player can set. The button with the brackets copies the lines that open the screen from a script.

The list of screens ends with ready ones to begin with: an empty panel, a first menu, a pause, the two ends *Won* and *Lost*, a counter, a health bar with coins, a dialogue. The first four menus open [by themselves](screens.md#menus-without-a-script): at the beginning, on the pause key, when something sends `won` or `lost`. The counter is seen in the game at once: `start` of *Screen* is on, and its number is `store.coins`. Tick `start` for a [display of your own](screens.md#a-display-without-a-script) that needs no script. [Your first screen](first-screen.md) goes through all of it once.

## All other files

A double click on a `.toml` file in the panel *Files* shows it as fields, in the same place: characters, items, moods, quests, faces, music, `game.toml`, `net.toml`, and files with numbers of your own. In the middle are the tables of the file, on the right the fields of the chosen table. The cross behind the name of the file leads back to the pictures. Things that can stand in the scene, such as characters, have *Show its values* in their menu instead. Files that have a panel of their own have a button that opens them there.

Names, defaults and choices come from the tables in this manual, so point at a field to read what it does. Comments beside or above a key in the file are shown too. A key the manual does not know is a field as well, with a kind that fits its value: numbers of your own need no registration.

A list of points `[[0, 1], [0.5, 3], [1, 4]]` with rising first numbers is drawn as a curve: drag a point, double click to add one or take one away. The colour curves in *Environment* work the same way. A list of `[place, red, green, blue, cover]` that ends at place 1 is a gradient: drag the marks under the bar, double click to add one, and choose its colour below. The numbers stay there for exact values.

Above the fields are buttons to duplicate, rename, move and delete the table, *Add a value …* takes a line such as `height = 2.5`, and *As text* shows the table the way it stands in the file. The plus over the tables adds another one, the sheet with a plus over the files (*Object → New file → New text file …*) makes a new file: a name with a folder, such as `numbers/waves`. Scripts read it with `data("numbers/waves")`.

## Tests

The panel *Tests* lists the [bots](testing.md) of the game with what each of them checks and how its last run ended. The triangle runs one without a picture in a process of its own, *Run all* runs all of them one after another, after reading every file and trying every scene. You can go on working meanwhile.

*Watch* lets the bot play inside the picture. When it has passed or failed, the game pauses, and you can look around. *Object → New file → New test* writes a bot that walks ahead for three seconds.

## Where the time goes

The panel *Profiler* answers two questions: where does the time of a frame go, and [why does my game stutter](performance.md#why-does-my-game-stutter)?

A game that shows 60 pictures a second has 16.7 ms for each. Such a picture is called a *frame*. If one of them takes 50 ms, you see a jerk: a stutter.

**Read the time at a glance**

At the bottom right stand the pictures a second, *CPU* and *GPU*: how long the processor and the graphics card work on one picture. Rest the mouse on *GPU* to see each step of the graphics card with its time, and above them how large the picture is drawn, in which quality and on which card. A photo of this list says everything somebody else needs to know about the speed of your computer.

**Find a stutter**

1. Open *Profiler* and press Play. Play until it stutters, then stop.
2. The curve shows the last 600 frames, about ten seconds. The green line is your target. A red dot at the top marks a stutter.
3. Press *Show the next stutter*. Above the curve you now read what happened in this frame and what helps. If the text is underlined, click it: the script opens at that line.

You can also click any frame in the curve. *Continue* goes back to all of them.

**Read a frame**

- The bars below the curve are the parts of the frame. A long bar took long. What stands below a bar happened inside it. *Processor* is the game itself, *Beside it* what another core did at the same time, *Card* the work of the graphics card.
- *wait for the card* is no work. The processor was done and waited for the graphics card.
- The list on the right has the same parts, the most expensive first. *own* is the time of the part alone, *whole* includes everything inside it, *longest* is its slowest frame. Click one of the three words to sort by it. Lines of your scripts stand below *script*, a click opens them.

**See whether a change helped**

1. Play, stop, and choose *Last play* under *Compare with*.
2. Change something and play the same place again.
3. The list now has a column *change*. Green became faster, red became slower. The grey curve is the old one.

*Save this recording as a file* keeps a recording for later. It then stands in the lists *Recording* and *Compare with*. The files are in `cache/perf/<game>/`, and `skald perf record` puts its own there too, so you can look at what an agent recorded. *Open a recording from a file* takes any path. Compare only recordings from the same computer.

| Button | |
|---|---|
| *Stop and look at this frame* | Stops the curve, *Continue* lets it run again |
| *Show the next stutter* | Goes to the next red dot, after the last to the first |
| *Remember these times …* | Compares everything from now on with everything until now, without stopping the game |
| *Target* | 60 or 30 pictures a second. At first it is what `fps` in `game.toml` says |

Ctrl+K finds all of them by name as well.

After a play the panel stays at *Last play*, until you play again or choose *Now* under *Recording*. *Now* shows your game while you play, and the editor at work while you edit, in a few large parts only. The interface of the editor also takes time, so the finished game is faster: `skald perf` and `skald play --bench` measure that. With [several players](networking.md) in one editor there are only the large parts.

## 2D scenes

A [2D scene](2d.md) is shown straight from the front, with a grid of 1 m and 10 m over the picture. The right or middle mouse button moves the view, the wheel zooms. Click a picture to select it: a line shows its edge, a green one its body, a circle the reach of its lamp. Moving, rotating, scaling, snapping, copying and the inspector work as in 3D, and prefabs and [sprites](2d.md) can be dragged in from the library: *Sprites* there are the pictures and figures in `sprites/`, and *Show it in motion* in the menu of one opens it in the panel [Sprites](#sprites). Pictures, bodies, layers, tiles, water and air follow every change at once.

![A 2D forest in the editor: the hero is selected, squares at its edges give its body a size, a circle shows how far its lamp reaches](../media/site/editor-2d.webp)

What is selected has squares to drag, all of them with the tool Select, and those that no other handle covers with the other tools:

| Selected | Drag |
|---|---|
| a thing with a `body`, an object with a `body2d`, also a part of a prefab copy | each side of its box, with Alt both sides at once. A round body has one square for its size |
| a lamp, or a thing with a `light` | its `range`. A spot also has the direction it shines in, or the `target` it shines at. A light on a thing also has its place there |
| `[[pool]]` | the four edges and corners of the water |
| `[canvas]` | the middle of the picture, and the edges and corners of `bounds` |
| `[[map]]` | its lower left corner |
| `[[link]]` | the points where it holds on, and where it hangs |

The squares snap to the grid when snapping is on, a direction to every 5°, Ctrl switches that. The value stands beside the mouse. Escape takes the drag back.

*Show → Solid tiles and bodies* (Alt+B) draws what is solid, exactly as the physics knows it: full tiles and slopes as green areas, floors that carry only from above as a line with arrows, bodies as blue boxes.

**Tiles** (T): choose a tile on the left of the picture and drag. Shift erases, Ctrl + click takes the tile below the mouse, Escape takes a stroke back. The four buttons paint with a brush, a straight line, a rectangle, or everything that is connected. The number beside them is the width of the brush, Ctrl + wheel changes it in the picture. Before you press the button you see what would come: the new tiles and the [edges of their neighbours](2d.md#tiles), as the game would choose them.

Ctrl + drag takes a piece of the map instead of one tile: a house, a stretch of bridge. All four buttons then paint with it, and it repeats where the stroke is larger. Empty places in it leave alone what is there. A click on its size above the tiles goes back to single tiles.

Signs that stand for a [prefab](2d.md#tiles) are in the same list. Painting beyond the edge makes the map larger to every side. What is written are the `rows` of the `[[map]]`, the way you would type them. The plus makes a new map, on the layer of the present one. A map with a `file` is changed in that file.

Below the tiles are the layers, the front one first: the eye sets `visible`, the arrows change the order, a click selects one and paints on its first map, the plus adds one in front, behind or beside the game, and the trash can deletes one that nothing is on.

**Pictures and figures**: the panel *Files* opens `sprites/<name>.toml` with fields for the sheet, its clips and, for a [figure of parts](2d.md#figures-of-parts-and-bones), every bone, part, reach and motion. Where another bone or motion is wanted, you choose from those of the file. A motion has a line for each bone under *Turn*, *Move* and *Grow*, the turns as curves whose points you drag. The slider above them holds the figures of the scene at that second, the button beside it plays the motion over and over. Changes are in the picture at once, before you save. The panel [Sprites](#sprites) shows the same file in motion.

### Tile sets

The panel *Tile set* shows `tiles/<name>.toml` in its picture. It opens from the menu *Window*, or with *Open in Tile set* above a tile in the panel *Files*. A picture in `tiles/` that has no text yet stands in the list of sets as *New from the picture*.

- **In the middle** the picture with its grid. A click selects the tile that uses this place, another click the next one that uses it. Frames show what belongs to the selected tile: its block of edges, more pictures by chance (*or*), frames of a moving tile, its inside (*fill*), places of its rules and decorations. A double click on a free place makes a new tile there. The right mouse button moves the selected tile, its inside or one more picture to the place below the mouse.
- **Solid parts** lie over the picture in blue, floors that carry only from above in green.
- **On the right** the tile large, with buttons for its form. The two handles set how high the floor is on the left and on the right side, in whole points of the picture, with Alt also between them. While *Click others* is on, every click on another tile gives it the same form.
- **Try it** is a small piece of map that is saved nowhere. Click or drag in it to add and remove tiles, and see whether edges, corners, insides and decorations fit.
- **Below** all fields of the tile with their explanations, and with no tile selected those of the whole set.

The maps of the scene follow every change, also before you save. A new tile gets a sign that no other one has.

### Sprites

The panel *Sprites* plays what is in `sprites/<name>.toml`, also when no scene uses it. It opens from the menu *Window*, or with *Open in Sprites* above a clip, a bone or a motion in the panel *Files*. A picture that has no text yet stands in the list as *New from the picture*: set `cell` to the size of one picture, then the sheet falls into its pictures.

- **In the middle** the figure plays the way it does in the game. The buttons below hold it, play it slower and jump to any moment. A clip with `once` starts again after a short rest. Names of events appear in the corner when they happen.
- **On the left** all clips or motions with their length, for a figure also its bones, each with the parts and bones that hang on it. The plus above adds a new one.
- **On the right** all fields of what is selected, with *The whole sheet* those above all tables.

**Clips from pictures.** The ring is the `foot`, the point that stands at the place of the thing: drag it, in whole points of the picture, with Alt also between them. Below the figure are the pictures of the clip, each as wide as it is long to see. Drag one to another place, click it to change how long it is seen or to give it an event, and use the right mouse button to repeat it, to take it out, or to let the clip run back again. Shift while changing the time sets all pictures. Below that is the whole sheet with the numbers that `frames` counts: a click adds a picture behind the selected one. The ghost above lets the picture before shine through. Clips that are tags of an [Aseprite file](2d.md#aseprite) are shown but changed in Aseprite, only events and what comes next can be added here.

**Figures of parts.** Click a bone or its name to select it. While the motion is held, the ring at its end turns it: this writes a key at that second into `turn` of the motion, in whole degrees, with Alt finer. A bone that did not move before also gets a key at 0, where it still stands as in the drawing. Bones that a `[reach.x]` leads to a goal follow their goal and have no ring of their own. The time line has a row for the events and one for everything a bone does. Drag a key to move it in time, double click a row for a new one, delete with the right mouse button. A motion with `over` is shown on the standing figure, without the motion it lies over in the game.

## Play

F5 plays the scene, Alt+F5 starts at the camera. Pressed while the game is still loading, it begins as soon as everything is there. F5 again or Shift+F5 stops and brings back exactly the state from before. F6 pauses and goes on, F7 goes one frame ahead. The game has mouse and keyboard from the start, Shift+F1 takes them back, and a click into the picture returns them.

### Scene and Game

There are two views of the same world. *Scene* is yours: fly around, select and move things, also while the game runs. *Game* shows what the player sees, through the camera of the scene. F5 brings *Game* to the front and stopping goes back to what was there before. Whoever wants both at once drags the tab of *Game* beside *Scene*, or into a [window of its own](#windows): then F5 leaves everything where it is. An orange frame lies around both pictures while the game runs, it is paler while the game is paused, and the line at the bottom says *Playing*.

The menu at the top right of *Game* sets the size of its picture: free, as large as the panel, or that of a certain screen, from a small laptop to a phone, or your own numbers. The game then calculates exactly this many points, and the panel shows them in the right shape. That is how you see whether a menu fits a phone, and how fast the game is at 1920 × 1080.

The keyboard beside it says who gets the keys while you play. Off, the game gets every key except those of *Play* and Shift+F1. On, combinations with Ctrl or Alt stay with the editor.

A view that nobody sees costs nothing. With both beside each other every picture is drawn twice. With the graphics preset *low*, and on a card in the processor with less than 6 GB of memory, the view you work in runs and the other one gets two pictures a second. On such a computer the previews of models and materials also give their memory back when the game starts. Both views share the pictures of a 2D game, so each is loaded once. While you edit, *Game* is drawn anew when the scene changes, not when you only fly.

### Quality

On a small graphics card, one in the processor with less than 6 GB of memory, the editor and Play begin with the quality *low*, and say so once. *Settings* (Ctrl+,) → *Quality of the pictures* changes it for all games of this folder, also while the game runs, and what you choose there stays. *By the card* is the usual way: *low* on a small card, elsewhere what the game begins with. This is only about the editor: a finished game [chooses for itself](settings.md#quality) at its first start.

### Going back in time

Everything you play is recorded. While the game is paused or the mouse is free, a timeline lies below the picture: drag the handle to any moment, F8 goes back three seconds, Shift+F7 one frame. The world is calculated again from the same inputs, so everything stands exactly where it stood then. If you changed a value or a script in between, you see the same seconds with the new value. Shift+F8 shows the recording from this moment on, with F6 you play on yourself: what came after is forgotten. Going back takes as long as calculating the time up to that moment since the last change of scene.

### Several players

A game with a [`net.toml`](networking.md) can be played together inside the editor. The number next to the play buttons says how many play, over which line, from the same house to a bad mobile connection, and what the others do: stand still, do what you do, or follow a bot with a `-- net:` line. F5 then starts a server and all players in this program, connected over a simulated line. No port is opened.

You sit with the first player. The row above the picture shows everybody with their ping, a click or F9 goes to the next one, also to the server, which shows what is really true. Point at a player to see how far in the past they see others, how often the server corrected them and how much they receive. The line can be changed while playing. Pause and single steps hold all of them at once. There is no way back in time here. A changed script starts the round again for all. A value changed in a panel is seen by the player in the picture, by the others after the next start.

Every player calculates a whole game, so four players and the server cost five times the time of one on the processor. The graphics card draws only the one you see. *Play from the camera* always plays alone.

A game that saves does so in a folder of its own while you play here, `cache/editor/<game>/saves`: neither the saves of `skald play` nor those of the finished game change, and they are still there tomorrow. *Play* › *Delete the saves from playing here* begins afresh. What you set in the options menu of the game counts until the editor closes.

The panels work while playing. What you change, add or delete is in the running game at once. Some things follow after stopping: rows of a `[[place]]`, scatter, ropes, cloth, joints, zones, the land, `[weather]` and `[sound]`. What a script changed about light, time of day or fire stays until you change the same table yourself. If the game is in another scene at the moment, your changes are there when it comes back.

### Play changes

After stopping, a line in the picture says what you changed while the game ran: *Keep* or *Discard*. *Show all* opens the panel *Play changes*, which has one line for each object and key with the value before and after, also while you play. The number on its tab counts the lines. What the game itself moves is not listed, only what you did in the editor.

The files of the scene stay untouched until you stop. Then the scene stands as before, plus every line that is ticked: a tick shows the change in the scene at once, without it the old value is back. *Keep* closes the list, and all kept changes together are one step that Ctrl+Z takes back. *Discard all* takes them all away, Ctrl+Z brings them back. Nothing has to be answered: whoever goes on working keeps what is ticked.

If somebody else changed the same value in a file in the meantime, the line says so and is not ticked, so that nobody's work is lost by accident. A change at a part of a [prefab](#building-by-hand) has a button at the end of its line: *Only this copy* writes it into this `[[prefab]]`, a click turns it into *All 6 copies*, and then it goes into the file of the prefab and every copy follows. The arrow at the top right of the panel changes the habit: *Tick nothing by itself* starts with an empty list of ticks, *Always keep without asking* keeps everything that nobody else has touched.

Scripts and texts are saved while the game runs, Ctrl+S writes them at once. A scene can be saved after stopping. If the editor ends while a game runs, the changes lie in `cache/editor/<game>/played.json`, and the panel offers them at the next start.

Scripts, shaders and textures reload as in `skald dev`: save the file, here or in your text editor, and the running game has it. *File* › *Open the script of the scene* opens the one that belongs to the scene, Ctrl+K and a part of its name any other.

## Saving

Ctrl+S writes the files, also what you are typing in a field at that moment, whichever window of the editor it is in. Closing the editor asks about it as about every other change. Until then, the game in the editor uses the unsaved texts. Every 20 seconds they are also written to `cache/editor/<game>/unsaved.json`. If the editor crashes, it offers them at the next start: *Bring back* is one step you can undo, *Ask next time* (also Escape) keeps the backup. A project can be open once at a time: a second editor says that it is open already, and in which process, and touches neither the files nor the backup.

If a file cannot be written, because it is write-protected or the disk is full, the message names it. All other files are saved, and what is not saved stays open, with its orange dot. If the backup fails too, the editor says so and tries again.

If a text editor or an agent changes a file that has unsaved changes here, both come together. Only where both sides changed the same value, the panel *History* asks whose counts, and the file is saved after that.

`cache/editor/` also holds the arrangement of the windows (`windows.json`), preferences (`prefs.toml`), the shortcuts you changed here (`keys.toml`), previews and the cameras of each scene. Nothing of it belongs into the repository.

## Versions

A version is the whole game at one moment. *Window* › *Versions* keeps them, shows what changed and goes back. Behind it is [Git](https://git-scm.com), a free program that has to be installed. You need to know nothing about it, and whoever does can use any other Git program beside it.

- **Begin.** *Keep the first version* prepares the folder of the game and leaves out `cache/` and `dist/`. If Git does not know your name yet, the panel asks for it. The name stands in every version, an e-mail address does not.
- **What changed.** Above is what differs from the last version: files that are new, changed or gone, and which objects in them. A click on a file shows the values before and after, or the lines of a script. *Take back the changes in this file* brings back only this one.
- **Keep.** Say in a few words what you changed, then *Keep this version*. What was not saved yet is saved before.
- **Go back.** A click on a version shows what it changed, *Go back to this version* makes the game what it was then. What you had and had not kept becomes a version first, *Before going back to …*, and going back is a new version at the top of the list. So nothing is lost, and you can go back from going back.

If the game is in a larger folder with one common history, versions hold only the game and show only what concerns it. A folder inside the game that has a history of its own, a package you are working on for example, is left out, and the panel says so.

It refuses to go back if that would overwrite a file that no version holds, because `.gitignore` leaves it out today. And it leaves Git alone while that is in the middle of something, joining two branches for example, or shows an old version instead of a branch.

Versions stay on this computer. The panel uploads nothing and never asks for a password. To keep a copy elsewhere or to work with others use a Git program such as GitHub Desktop.

## Packages

A [package](packages.md) brings finished parts, models, materials or scenes that several games can use. *Window* › *Packages* shows those of the game and does what [`skald package`](packages.md#taking-a-package-from-somebody-else) does. What is not saved yet is saved before.

| | |
|---|---|
| *In this game* | A click on a package shows where it comes from, who needs it and whether there is a new version. *How to use it* opens the text it brings. *Make it mine to change* copies it into `packages/` of the game. *Remove* takes it out, together with what only it needed. If the game still uses it, the panel lists the places instead, and a click opens each |
| *In your folders* | Packages in `packages/` that this game does not use. *Check it* looks at the files and lets its bots play the examples |
| *Find a package* | Looks through the list of Skald and your [own lists](packages.md#a-list-of-your-own). Nothing typed shows everything |
| *From somewhere else* | A package from Git with the name of its version, or from a folder. The path begins in the folder of the game |
| *A package of your own* | Creates `packages/<name>`, a small one that works |

Before something from somebody else comes into the game, the panel shows a card: who made it, where it is from, what it brings, whether it uses the network, and its licence. Only *Yes, take it* changes the game.

Some parts of the engine became packages. If a game still uses one of them, the message in the console, in the picture and in the box of a stopped game has a button, for example *Add the package platformer*: one click, and the game runs again. A game from before Skald 0.3.0 also uses [names that have changed](changed-names.md). The editor says so when it opens the game, and *Bring the game up to date* converts it and adds the packages it needs, like [`skald upgrade --packages`](cli.md#skald-upgrade---objects---packages---dry---undo). The old files stay in `cache/upgrade/`, and `skald upgrade --undo` brings them back. If an upgrade was interrupted, by a power cut for example, the editor says that only some of the files are new, and the same button puts that right.

While it is open, the panel asks the lists of the packages in the game for new versions. It uploads nothing.

## Free assets

*Window* › *Free assets* searches [models, surfaces and skies](free-assets.md) from Poly Haven that are free for every use. Write what you need in English and press Enter, or search without a word to see what is loaded most. *Take it* below a picture loads the thing into the game: a model stands among your files, a surface becomes a material, a sky can be chosen in *Environment*. A click on a picture shows who made it, how large it is and its page. *Pictures* says how fine the textures are, 1k, 2k or 4k.

If something else in your game has the name already, nothing is written over, and a button offers another name. The window asks Poly Haven only when you search or take something. Where each thing came from is written in `assets.toml`.

## Building the finished game

The panel *Build* makes what others get. *File* › *Build the game* asks first: it says how long the last time took, saves what is not saved yet, and offers *Only check* instead. *File* › *Check the game* only looks for mistakes. Both run beside the editor, so you can work on. They read the files, so a check or a build from the panel asks if something is not saved.

| | |
|---|---|
| Result | the game for computers with the same system as yours, [a web page](browser.md) for a 2D game, or a [server](shipping.md#a-server-by-itself) for Linux, for Linux on ARM or for Windows. A server needs a [`net.toml`](networking.md) and no graphics card |
| Files, Textures | how the game is divided into files, and the longest side of its textures. Both go to [`[build]`](shipping.md#ways-to-split) in `game.toml` and count for `skald build` too. A server does not need them |
| Program of the server | empty for the one that comes with Skald, or a file of your own. A path begins in the folder of the game |
| *Only check* | does what [`skald check`](cli.md) does: reads every file and runs every scene for three seconds |

While it builds, the bar shows the three steps: checking, preparing, writing. *Stop* ends it. *Build the server*, also in the search with Ctrl+K, makes the kind of server chosen last. Afterwards the panel shows the folder, its size and what is inside, *Open its folder* and, for a game, *Play it*. A web page comes as a folder and as one file to upload. If something is wrong, every mistake has a line of its own, and a click opens the place.

**A web page**: *Try it in the browser* packs the saved files and opens them in your browser, at an address only this computer can reach. After a change, save and load the page again, *Stop the page* ends it. *Build the web page* makes what you upload. If the part of Skald that runs a game in a browser is missing, the panel says so before you begin.

Nothing is uploaded. What you do with the folder is up to you, see [Shipping a game](shipping.md).

## Windows

On Windows the editor has no bar of the system above it. Its own top bar does that work: the three buttons at the right make the window small, large or close it, and every free place in the bar moves the window. A double click there makes it large and back, a right click opens the menu of the window. Resting on the middle button offers the places of Windows 11, and dragging to the edge of the screen and the Windows key with the arrows work as in every other window. The name of the project at the left opens its settings, another project or a new one. In a window too narrow for all menus they wait behind one button. On Linux the window keeps the bar of the desktop.

At first only the panels stand there that everybody needs: *Hierarchy*, *Scene* and *Game*, *Inspector* and *Environment*, *Files* and *Console*. The plus beside the tabs shows all of them by topic, with a search that also knows other words for them. What you click opens beside these tabs. The menu *Window* has the same list.

The three dots at the end of the tabs, or a right click on a tab, move the panel to the left, to the middle, to the bottom or to the right, open it in a window of its own, for example on a second monitor, or close it. Dragging a tab works as well. Close a window of its own and its panels return. Shift+Space fills the window with the panel under the mouse, and again brings the others back.

| Go to | With |
|---|---|
| Scene, Game | Ctrl+1, Ctrl+2 |
| Inspector, Hierarchy, Files | Ctrl+3, Ctrl+4, Ctrl+5 |
| Animation, Profiler | Ctrl+6, Ctrl+7 |
| Versions, Console | Ctrl+0, Ctrl+Shift+C |

### Layouts

The button at the top right chooses how the windows stand: *Default*, *Scene and Game side by side* or *Small screen*. A window narrower than 1,500 points gets the one for small screens by itself, until you choose or move something. *Choose by the width of the window* turns that on again. A panel that opens over the *Inspector* there, such as *Material*, gives the place back as soon as you select something else. A material that nothing wears yet stays open until it is on something, and a panel whose tab you click yourself stays too. On the small screen *Animation* is a tab beside *Scene* and *Game*, and *Files* shows its kinds and folders in a menu at the top. *Window* › *Default layout* starts over.

*Save the layout …* keeps the arrangement under a name, for all your projects. *Save to file …* writes it to `editor/layouts/<name>.json` of the game, so that everybody who works on it has it.

### Shortcuts

*Settings* › *Shortcuts* lists every command with its keys. A click on a line and the next key belongs to it. Whoever had that key loses it, the arrow brings the usual one back.

| Profile | |
|---|---|
| *Unity* | the keys Unity has, the one a new editor starts with |
| *Skald until 0.2* | the keys of earlier versions: Ctrl+P finds anything, Q selects, Ctrl+1 to 4 remember a camera |

*Save as …* makes a profile of your own out of the keys as they are now, for every project. It is a text file in the folder `keys` beside your other settings of Skald.

The same key can do different things in different windows: Ctrl+Shift+F aligns with the view in the picture and finds a text everywhere else. The window you clicked last or dropped something into counts, a line at its top shows which one it is.

## Without hands

`skald edit --script steps.json` runs the editor without a window (with `--projects` it begins in the window with the projects; its list and the default folder are then empty ones of their own, deleted at the end), performs the steps and exits with an error if one fails. `--shot out.png` saves a picture of the whole editor at the end. `--size 1920x1080` and `--scale 1.5` set the size and the scale of the interface. `--bar` adds the three buttons of the window, as the editor looks on Windows.

```json
[
  { "click": "lamp" },
  { "see": "Light" },
  { "drag": { "from": { "world": [0, 1, 0] }, "to": { "view": [0.7, 0.5] } } },
  { "key": "Ctrl+Z" },
  { "eval": { "code": "return world:find('lamp').pos.x", "is": 2 } },
  { "shot": "cache/editor/lamp.png" }
]
```

| Step | |
|---|---|
| `click`, `double`, `menu`, `hover` | left, twice, right mouse button, only move there |
| `drag` | `from`, `to`, optional `button` (`left`, `right`, `middle`), `keys` (`Alt`, `Ctrl+Shift`), `steps`, `shot` (a picture just before letting go) |
| `hold` | `Ctrl`, `Shift` or both, held down until the next `hold`. `""` lets go |
| `scroll` | `at`, `by` |
| `key`, `type` | `Ctrl+K`, text into the focused field |
| `press`, `choose` | while the game is played: an action of the game such as `pause` or `menu_down`, a click on a block of the screen on top such as `pause/resume` |
| `run` | id of a command, for example `edit.undo` |
| `scene` | open this scene |
| `project` | open the project in this folder, also from the window with the projects |
| `panel` | id of a panel to bring to the front, for example `sound` |
| `camera` | `pos`, `target` |
| `wait` | frames, 60 per second. Then the editor finishes reading files that have just changed and a model that has just come into the scene, for at most 10 seconds |
| `settle` | wait until everything is loaded and every preview is drawn, at most this many seconds |
| `see`, `miss` | this text must be visible, must not be visible |
| `eval` | Luau in the world that is visible, `is` is the expected result |
| `shot` | picture of the whole editor |
| `await` | wait until this text is visible, or until this element is there and enabled, at most 180 seconds |
| `patience` | how many seconds every `await` after this one waits at most, for example `1500` before a game is built |
| `check` | state of an element: `element` with `kind`, `inside`, `nth` as below, then `value`, `on`, `open`, `enabled`, `by`, `was`, or `gone` if it must not be there |
| `tree` | all elements as text, compared with `file`. `inside` takes only one panel or group |
| `file` | a file of the game on the disk: `path`, then `is` (the file it must be equal to), `has`, `lacks` (lists of texts) or `gone` |
| `broken` | the game does not load, and this text is in the message. Without this step such a game ends the run. Not with `--no-gpu` |
| `rest` | nobody touches anything for this many seconds: how often is the editor drawn? Only with `--no-gpu` |
| `cost` | draw this many frames one after another: `costs` then says for each of its steps the milliseconds in the mean and at most. `interface` and `processor` are times of the processor, `waiting` is its wait for the card, `card` and what follows are times of the card. Only with a card |

A place is a visible text, `[x, y]` in points, `{"view": [0.5, 0.5]}` as a share of the picture of the game, `{"world": [x, y, z]}` or an element.

### Elements

The editor describes what it shows as a tree of elements, the one a screen reader would get. Each has a kind, a name, often a value, and says whether it is on, open, disabled or hidden, never where it is:

```text
panel "Hierarchy"
  field "Name, model, tag, kind:light …" = ""
  row "Lights" = "2" open
  row "lamp" level 1 on
```

`{"element": "lamp", "kind": "row", "inside": "Hierarchy"}` finds one. `kind` and `inside` (a panel, bar, window or group) can be left out. If several fit, the last visible one counts, `nth` takes another, counted from 1: the three numbers of a position have the same name. `"by": [40, 0]` is a place so many points to the right of its left edge and below its middle. A name that is only part of one counts if there is no exact one. If a step fails, the whole tree is printed.

What can be clicked in the picture of the game is there as a `mark` in one of three groups: `Handles` of the tools (`Move along x`, `Scale along y`, `Stretch to +x +y`), `Symbols` of lights, zones and whatever else has no body, each with the name of its thing, and `Grips` of what is selected (`Range`, `Upper edge`, `Looks at`, `Point 3`). Only tiles are missing. The eye and the lock of a row in the hierarchy, *Hide crate* and *Lock crate*, are there while the mouse is over the row or they are on.

Screen readers get the same tree from the open window, on Windows and on Linux. The tree is only made once one of them asks for it, until then it costs nothing. With a real one nobody has tried it yet.

What a panel paints itself needs a name, otherwise neither a test nor a screen reader finds it: `resp.named(Role::Row, title).on(chosen)`, see `crates/skald-editor/src/named.rs`.

### Without a graphics card

`skald edit --no-gpu --script steps.json` runs the same editor and the same game without drawing them, in a few seconds and on any computer. A click into the picture is answered from the triangles of the models. `shot` is left out and listed under `skipped`, `drawn` counts how often the picture of the scene would have been drawn anew. Rewinding, playing with several players on one computer, clicks into the picture of a 2D scene and previews need a graphics card. While it runs it takes the commands for [objects](cli.md#skald-object-component-prefab-data-edit-git-editor) and [files](cli.md#skald-file) from other programs, like the editor with a window. Commands about the running game that answer in words work too, such as `skald describe`, `skald query`, `skald press` and `skald eval`: [the same ones as in `skald dev` without a graphics card](cli.md#without-a-graphics-card). The first of them takes a moment longer, since the game is loaded once more for it. Those that need a picture such as `skald look` it refuses and names another way.

`--no-gpu` never loads a model or a material, so it does not notice a model that needs a material nobody has. `skald edit --paper --script steps.json` does: it is the editor as it runs on a graphics card, with all its loading and every pass of the picture, on a [card made of paper](architecture.md#the-list-of-a-frame) that accepts everything and draws nothing. Whatever would end the editor on a real card before the first pixel ends it there too, and a run that leaves a game that does not load fails. New materials always arrive there three seconds late, after whatever wears them: with a real card that happens only now and then. It takes a few times as long. `shot` is left out here as well, and `rest` does not work.

### A test of the editor

The tests of the editor are in `crates/skald-cli/tests/elements/`, one JSON file each, and run with `cargo test`. To write one:

1. Write the steps into `elements/<name>.json`. Paths in `tree` and `file` begin at that folder. The game in `elements/game/` is small and full of comments, a copy of it is opened.
2. Add a function to `crates/skald-cli/tests/elements.rs`: `Project::cellar("<name>").run("<name>.json", &[])`. `run_on("--paper", …)` instead loads and draws like with a graphics card: worth its time where models, materials or shaders come into the game.
3. Let the files it compares with be written: `SKALD_ACCEPT=1 cargo test -p skald-cli --test elements`. Read them before you commit them: they say what counts as right from now on.

After an intended change the test fails and shows the lines that are different. Step 3 writes the new state. If the tests ran only on GitHub, `gh run view <run> --log | python scripts/accept_trees.py` takes it from there.

## A new panel

A panel is a type that implements `Panel`, and one line in the list `PANELS` in `crates/skald-editor/src/panel.rs`. It gets everything it needs from `Cx`. This is a complete one, `crates/skald-editor/src/census/mod.rs`:

```rust
//! Counts the models of the scene. A click selects all things with this model.
use crate::{
    action::Action,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    theme::{icons, widgets},
};
use egui::{ScrollArea, Ui};
use skald_edit::Item;
use std::collections::BTreeMap;

pub const PANEL: PanelInfo = PanelInfo {
    id: "census",                                  // in saved layouts, never changes
    title: "Census",
    icon: icons::RULER,
    help: "How often each model stands in the scene",
    home: Home::Right,                             // where it opens the first time
    actions: &[
        Action::new("census.clear", "Take all tints away", "", |cx| {
            let all: Vec<Item> = cx.ed.docs.list().iter().map(|i| i.id.into()).collect();
            cx.ed.edit("Take all tints away", |p| all.iter().try_for_each(|i| p.unset(*i, "tint")));
        })
        .menu("Edit"),
    ],
    make: || Box::new(Census::default()),
};
#[derive(Default)]
struct Census {
    search: String,
}
impl Panel for Census {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::search(ui, &mut self.search, "Search the models");
        let mut models: BTreeMap<String, Vec<Item>> = BTreeMap::new();
        for i in cx.ed.docs.list().iter() {
            let model = cx.ed.docs.p.get(i.id, "model").and_then(|m| m.as_str().map(String::from));
            model.into_iter().for_each(|m| models.entry(m).or_default().push(i.id.into()));
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (name, items) in models.iter().filter(|m| m.0.contains(&self.search)) {
                if ui.selectable_label(false, format!("{}  {name}", items.len())).clicked() {
                    cx.ed.select.set(items.clone());
                }
            }
        });
    }
}
```

Add `pub mod census;` to `lib.rs` and `&crate::census::PANEL` to `PANELS`. Its commands appear in the menu, in the search and in the list of shortcuts by themselves.

### What is in `Cx`

| | |
|---|---|
| `cx.ed.docs` | the open scene. `docs.list()` all things, `docs.p` the project of [`skald-edit`](../../crates/skald-edit/src/lib.rs): `get`, `value` (with default), `set`, `add`, `delete`, `make_prefab` … |
| `cx.ed.edit(label, \|p\| …)` | the way to change files: one step for undo, all or nothing, errors become a message |
| `cx.ed.step(ctx, label, \|p\| …)` | the same for sliders: everything until the mouse button goes up is one step |
| `cx.ed.select` | selection: `items()`, `primary()`, `set`, `add`, `click`, `hidden`, `locked` |
| `cx.ed.look` | camera, tool and view of the picture. `look.proj()` converts between world and window |
| `cx.ed.library` | everything the game has. `names(kind)`, `has(kind, name)`, `thumbs.get(ctx, entry)` |
| `cx.ed.ask(Ask::…)` | jobs for after the interface: open a scene, play, rebuild |
| `cx.ed.run("edit.undo")` | run a command |
| `crate::code::go(cx, "scripts/a.luau:12")` | from a message to the place it names: script, thing of the open scene, or the panel for this file |
| `cx.ed.toasts`, `cx.ed.prefs`, `cx.ed.keys`, `cx.ed.play` | short messages, preferences, shortcuts, state of playing |
| `cx.live` | the running engine, `None` while the game loads: `a` files, `game.world`, and `r` the renderer, `None` without a graphics card |

You never have to move a change into the picture yourself. The editor compares the texts with the world after every frame and updates what differs.

### Another kind of file

The panel *Files* needs no code for a new folder of a game. For good names and defaults add an entry to `KINDS` in `crates/skald-editor/src/data/kinds.rs`: the folder, a title, an icon, and for each table of the file the table of the manual that explains it, for example `part("[bus.*]", "sound#bus.<name>")`. `data/words.rs` explains how tables of the manual are found. A table with the header `kind`, Makes, *Its keys* gives every kind keys of its own, as for the [layers of a land](land.md#layers).

### Building blocks

* `inspector::form::show(ui, cx, &items, fields, filter)` shows fields for any things, with reset, editing of several at once and undo. Lists, tables in tables, names of other things, points, curves (`Hint::Curve`), gradients (`Hint::Ramp`) and lists of tables such as wheels (`Hint::Tables`) have widgets of their own, nothing is shown as raw text. `inspector::schema::fields(kind, key)` derives them from the Rust types of the scene. How a key looks (range, unit, colour, choice) is one line in `inspector/hints/`; `Hint::Maybe` is for a value that is usually left out, its title in `inspector/names.rs`, its explanation comes from [scene format](scene-format.md). Which keys only some shapes use is in `inspector/fits.rs`: a point light shows no cone unless the file has one or you filter for it.
* `preview::ui(ui, cx, &asset, rect)` shows a model, material, prefab or character in full graphics, the mouse turns it. It follows unsaved changes.
* `drag::Load` is what hangs at the mouse while dragging, for all panels: `drag::start(ctx, load)`, `drag::held(ctx)`, and `drag::asset(ctx)` for exactly one thing of the library.
* `theme` has all colours, `theme::icons` all symbols, `theme::widgets` search fields, sections, tool buttons and the look of an empty panel. Panels do not invent colours of their own.
* `preview::trial(ui, cx, kind, trial, key, rect)` does the same for something that is written nowhere: `Trial` holds the text of a small scene, of its materials and of an effect.
* `code::Sheet` is the text field for Luau and Slang with line numbers, colours, search and errors at their lines.
* `prompt::Prompt` asks for a word, `question::Question` for a decision.
* `Panel::state` and `restore` keep what belongs to the arrangement of the windows, `Panel::bar` draws buttons next to the tabs.

Work that takes longer than a millisecond belongs on a thread. Ask with `ui.ctx().request_repaint()` for the next frame while something is moving, otherwise the editor rests: it draws nothing and wakes up once a second. A thread that has something to show calls `ctx.request_repaint()` or `wake::draw()`, whoever must be asked again and again belongs into `Editor::waits`.

### How it draws

`Shell::frame` computes one window with egui, `paint::Painter` draws the triangles with our own renderer into one image per window. The view *Scene* is the texture `paint::PICTURE`, the view *Game* `paint::GAME`, that of the studio for previews `paint::PREVIEW`, `paint::bindless(image.tex)` shows any other image of the renderer. Selection outline, grid and picking by pixel are passes in `crates/skald-render/src/frame/editor.rs`. They exist only with the feature `editor` and only while `View::edit` is set. `skald build` leaves the whole editor out.

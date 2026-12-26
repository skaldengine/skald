The newest state of Skald, built automatically. It is for everybody who wants to try what is new and tell us what breaks, not for a game you are about to publish. Make a copy of a project before you open it with this version. The last finished version is [here](https://github.com/{repo}/releases/latest).

Commit [`{short}`](https://github.com/{repo}/commit/{commit}) from {date}{since}.

**Playing together:** the network protocol is 9 from now on, so this version cannot play with older nightlies, 0.2.1 or 0.2.2. Everybody in a game needs the same one.

**New since the nightly of December 25**, in part already in the first one of December 26:

- Intel graphics: the shaders are written the way the driver of Intel understands them. If the graphics card stops all the same, the message of the next start names the step.
- 3D games no longer demand a graphics card with mesh shaders and ray queries. Without them the picture is simple: materials, sunlight with shadows, sky and smooth edges, but no lamps, reflections, grass, water or effects yet.
- The editor has windows for the files of a game, for packages, versions, building and the settings of a project, and it knows the keys one is used to from Unity.
- Scripts can be stopped at a line or at a mistake, with all values in view: in the editor with a click beside the number of the line or F9, in VS Code after `skald vscode`, or with `skald debug`.
- Every name in the files of a game is English now. `skald upgrade` converts a game and keeps the old files in `cache/upgrade`.

**Games made with an older version:** 2D platform games and metroidvanias need one command in the folder of the game: `skald package add platformer`. A new game of these two kinds needs the internet the first time, because it loads this package. Games that use slashes, spells or strikes of the engine need `skald package add effects`.

**In a browser:** {player}

**What is not proven**

- No real Intel UHD has shown this version yet, neither in 2D nor in 3D. The same goes for other cards without mesh shaders and ray queries.
- The automatic build has no graphics card. It makes, checks and plays a game without a picture.
- On Linux nobody has run Skald with a graphics card.
- {tests}

| File | |
|---|---|
| `skald-nightly-windows-x86_64.zip` | The engine with editor for Windows. Unpack it and start `skald.exe`, or let the Skald Hub install it |
| `skald-nightly-linux-x86_64.tar.gz` | The same for Linux |
| `skald-server-…` | Only the server, without window and sound. The engine already contains all three |
| `SHA256SUMS` | Checksums of the other files |

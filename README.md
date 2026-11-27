# matcha-for-vanilla-rp-generator
A simple script that takes in a .toml file and the zip to the matcha resource pack and removes/changes stuff from it according to the .toml file

# How items are removed.

A priority system is used! If something can fall under multiple settings between fully keeping
it and fully removing it, the combination of settings that keeps the most will be used.

This is practice mostly just means that when there is a chouce between "remove" and "keep",
that "keep" is always picked.

Also by default if a file does not fall under any category it is assumed to be "keep"

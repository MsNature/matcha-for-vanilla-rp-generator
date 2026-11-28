# Matcha for Vanilla Resourcepack Generator!
A simple script that removes some files from matcha to make it vanilla-friendly!

# Why did I make this?
I've been playing matcha recently and I really like it! I also like playing
on minigame servers though and they use the vanilla-looking items for who knows
what, and I want my game to look consistent.

But I LOVE the work klei (and co) has done on the resourcepack and I don't wanna use
a vanilla-look when playing in my matcha world.

So I removed files by hand... but that takes a while sadly, plus if I ever wanna readd
or change something it is time consuming :/

And then I remembered... a deep dark memory from a distant past... I know how to code...
And so I made this lil script to remove/change files from matcha as I please!

It is a CLI so you gotta use the SQWEARY TWERMINAL but like I can use it and that
is all I care about xD

I did still try to make it flexible enough where you can realisticly do other
things with it. TBH outside of downloading matcha from da internet there is
nothing that makes this script acctually be tied to matcha, you can use any
resourcepack and add/remove items willynilly!

I also made it bc I've had a lot going on atm and this helped me relax by coding
something ik I am likely gonna use. Plus coding is fun :)

Anyway, have a good day yall <3

# How items are removed.
A priority system is used! If something can fall under multiple settings between fully keeping
it and fully removing it, the combination of settings that keeps the most will be used.

This is practice mostly just means that when there is a chouce between "remove" and "keep",
that "keep" is always picked.

Also by default if a file does not fall under any category it is assumed to be "keep"

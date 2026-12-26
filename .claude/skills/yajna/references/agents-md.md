<!-- part of the yajna skill, written by `yajna skill` -->

# The project's AGENTS.md

`AGENTS.md` at the root of a repository is what every agent reads before it works there, whatever its harness. It is the
owner's, and yours to keep true. Everything in it is read at each task by somebody who cannot tell a stale line from a
true one, so each line has to earn its place.

## What goes in it

A line belongs there when **an agent that reads the code would still get it wrong without it**:

- **How to run things**, as commands that work when they are pasted: enter the environment, build, run one test and all of
  them, format. Which are slow, which need a network or a machine.
- **What must hold and no check will say.** Mark what is by hand, so that nobody takes a passing check for enough, and name
  the check for what one does hold.
- **Where things are**, when the names do not tell: the two or three directories that matter, what each knows and must not
  know, which files are generated and from what.
- **What this project does unlike most**: a tool it never uses, a command that is the owner's to run, how commits are written.
- **What takes a person's yes**: a push, a release, a migration, data that cannot be made again.

What does not: what the code or `--help` says, a tour of every file, the history of a choice (a decision record), what was
tried and dropped (the project page's *Lessons*), the state of the work (its phases), advice that holds anywhere ("write
clean code"), and anything secret. The rules of the notebook are this skill's: link to it, do not copy them.

## How to write one

1. **Read before you write**: the README, the flake or the manifest, CI, the last commits. Take the commands from there and
   **run each one** before it goes in. What you could not run, say so to the owner and leave it out.
2. **Ask the owner** for what no file says: what agents keep getting wrong here, what they may never do. Those are the
   best lines it will have.
3. **Order it by need**: a sentence on what this is and where its design is kept, the commands, the rules, then git. Imperative,
   one rule a bullet, with the reason when somebody would otherwise be tempted to break it.
4. **Keep it short.** Over some 150 lines it is skimmed, and the rule that mattered is missed. A part that only concerns one
   directory goes into an `AGENTS.md` in it; a long procedure into a document that is linked with when to read it.
5. **One file.** Where a harness reads another name, that file only points here: `CLAUDE.md` with the line `@AGENTS.md`.

## How to keep it true

- **A change that makes a line wrong changes the line**, in the same commit: a renamed command, a check that now holds what was
  by hand, a directory that moved.
- **When you did something wrong that a line would have prevented**, or the owner corrects you on something that will come up
  again, propose the line. When a check could hold it instead, propose the check: it is not forgotten.
- **Take out** what is no longer true, what a check has taken over, and what nobody would get wrong. A file that only grows is
  not kept.
- **The owner's rules are the owner's.** Mend a fact, a path or a command as you go and say so; never loosen, drop or add a rule of
  conduct (what may be pushed, deleted, installed, approved) without being asked. When a rule stands in the way of the task,
  say so and follow it.
- **Before you report**, when you touched what it describes, read it once against what you changed.

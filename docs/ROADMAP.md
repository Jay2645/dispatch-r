# Roadmap

The order in which Dispatch-R is being built, and where each piece stands.
What each piece must do is in [requirements.md](requirements.md); the reasons
for the order are in its section 2 ("Order of work") and in
[VISION.md](VISION.md). The order can change when the project's owner changes
it, and this file changes with it.

**Status words:** *done*; *in progress*; *next* (can be started now); *later*
(waits for work before it).

## Groundwork

| Piece | Status |
|---|---|
| Requirements, vision, contribution rules and how work is reviewed | done |
| Architecture outline ([record 0001](architecture/0001-architecture-outline.md)) | done |
| Automatic checks: formatting, lints, tests, a browser build of the core, documentation, comment policy, private references, no `unsafe`, dependency licenses, the oldest supported Rust | done |
| A mirror of the repository on Tangled (PROJ-2) | done |
| The choice of translation tool ([record 0002](architecture/0002-translation.md)) | in progress |
| The look and navigation of the program: jobs, the Realistic and Friendly looks, the region setting, the words used | in progress |

## Know what you own and where it is

| Piece | Status |
|---|---|
| Design mockup of the inventory screens, in both looks | in progress |
| Experiment: a web page written in Rust, loaded on a real phone over a home network with no internet. Is it small and quick enough? (ORD-3) | next |
| Experiment: does real JMRI accept a railroad folder that Dispatch-R has changed and saved? Tried on a copy. (ORD-3) | next |
| The inventory record: the inventory model, drawn from real JMRI folders | next |
| **Read-only inventory screen.** Opens a JMRI folder strictly read-only: find a box by its code and see what it holds, pick lists ("all my hoppers"), the next box code, the list of things still to find and label, what is bad-ordered or at a work stage. Changes are still made in JMRI. Ships with an install guide. (ORD-2) | next |
| Writing to a railroad: the storage record, sign-in, the permission check, entry points, and a guide to setting Dispatch-R up on a computer or in a container | later |
| Inventory you can change: record a new car with the next box code, move things, bad-order them, all written back so JMRI sees it (INV-1 to INV-18) | later |
| Inventory away from home: log a breakage or a purchase on a phone with no connection and send it when back in reach; printed labels; photos through a photo library | later |

## Pick a train and run it

| Piece | Status |
|---|---|
| The track record, the safety record and the hardware record | later |
| How open projects that speak LocoNet handle its published specification and Digitrax's trademark, settled before any LocoNet code is written (HW-8) | next |
| Roster, throttle and phone throttle, with the simulated command station | later |
| LocoNet as the first hardware connection, and the WiThrottle server for existing throttle apps | later |
| The public interface opened to other programs, with API tokens (ACC-6, ACC-7) | later |

## Control the layout and share it

| Piece | Status |
|---|---|
| Switches, sensors, lights and track power | later |
| Guests driving from their own phones; people and permissions | later |

## Real railroading

| Piece | Status |
|---|---|
| Industries, routes and trains, car forwarding, manifests and switch lists | later |
| Timetables and a fast clock | later |

## Before decoder programming

| Piece | Status |
|---|---|
| DCC-EX's own protocol as the second hardware connection, and the IoTT Stick's extras | later |
| Moving a layout that JMRI runs today over to Dispatch-R without losing what Home Assistant knows about it | later |

## Program a locomotive

| Piece | Status |
|---|---|
| Whether JMRI's decoder library may ship beside Dispatch-R, settled before the first installer (JMRI-6) | next |
| Reading and writing decoders, using JMRI's decoder library | later |
| Speed matching | later |

## Tie into the smart home

| Piece | Status |
|---|---|
| Home Assistant and MQTT in both directions | later |
| The assistant interface (AI-1), with a security review before it is offered | later |
| Lights that follow the fast clock; accessories of every kind | later |

## Shows and clubs

| Piece | Status |
|---|---|
| Checking a railroad out to a show laptop and back; visiting equipment; a supervised public throttle; an arrivals board | later |

## Signals and dispatching

| Piece | Status |
|---|---|
| A track diagram, signals that follow occupancy, the dispatcher's desk | later |

## Automation

| Piece | Status |
|---|---|
| Built-in recipes, Node-RED nodes, Python scripts | later |

## Share the hobby

| Piece | Status |
|---|---|
| AT Protocol records, operators from afar | later |

## Alongside, when they are wanted

| Piece | Status |
|---|---|
| Installers and automatic updates, once the decoder library question above is settled | later |
| Loadable plugins | later |
| More LocoNet USB interfaces, and programming Digitrax boards | later |

# Dispatch-R vision

Dispatch-R aims to do everything [JMRI](https://www.jmri.org/) does, with an
interface built around the railroader instead of around the software's
internals. JMRI is powerful but hard to navigate: many windows, tabs and
settings in places nobody would think to look. Dispatch-R should feel
simple, direct and obvious.

## Guiding principles

1. **Railroader first.** Organize the UI around what someone wants to *do*
   ("run a train", "add a new car"), not around subsystems ("LocoNet
   monitor", "Operations > Tools > ...").
2. **Obvious over configurable.** Good defaults, progressive disclosure.
   Advanced settings exist, but never block the common path.
3. **Any device.** A friend should be able to run a train from their own
   phone, either through an existing throttle app (WiThrottle protocol) or
   by opening a web page. No install for guests.
4. **Hardware-agnostic core.** Command stations (DCC-EX, Digitrax LocoNet,
   and more later) plug in behind one common interface.
5. **Safe Rust only.** No `unsafe` in our code. Try every alternative first.
6. **Works offline, owns its data.** Runs on the layout's own computer
   without any cloud account. Online features (like AT Protocol) are opt-in
   extras.
7. **Permissive license (MIT or Apache-2.0)**, so the hobby can reuse any
   piece, such as a protocol crate, anywhere. JMRI compatibility comes from
   matching its file formats and behavior, never from copying its code.

## What a railroader should be able to do

| Goal | Notes |
|---|---|
| Pick a train and run it | Roster with photos, one tap to a throttle |
| Program a new locomotive | Decoder programming (service mode and on main), decoder definitions, friendly CV editing |
| Control the layout | Turnouts, sensors, routes; talk to DCC-EX and Digitrax LocoNet first |
| Add rolling stock | Categorize, store on or off layout, record which industries a car serves |
| Real railroading | Car forwarding, switch lists and manifests, like JMRI Operations |
| Fast clock | Model-time clock that can drive smart lights (sunrise/sunset on the layout) |
| Accessories | Lights, sound, animations, anything with a DCC or network address |
| Smart home | Home Assistant and MQTT integration, both directions |
| Signals | Signal masts, aspects, signal logic |
| Be a dispatcher | CTC-style panel, track warrants or train orders, block occupancy |
| Automation | Automated trains, from simple back-and-forth to full dispatching |
| Guest operators | Friends drive from their phone: WiThrottle compatibility plus a web throttle |

## Nice to have: AT Protocol

Optional [AT Protocol](https://atproto.com/) (Bluesky) integration. It
should never be required and never need an account to use Dispatch-R. Ideas
to evaluate:

- Sign in with a Bluesky/AT handle to share a layout, roster or session.
- Publish operating-session logs or "train sheets" as AT records.
- Share decoder setups or rolling-stock records between modelers.

## Hardware context

- First command station: **DCC-EX**.
- First-class targets: DCC-EX and Digitrax LocoNet.
- JMRI supports many more systems; port them as demand appears.

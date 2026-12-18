# PhysLean dependency

This directory contains the unmodified [PhysLean dimension module](https://github.com/leanprover-community/physlib/blob/d1a1415f06e6a0cb4eb6a6f657493e5ce0295899/PhysLean/Units/Dimension.lean) by Joseph Tooby-Smith, pinned to tag v4.24.0, commit d1a1415f06e6a0cb4eb6a6f657493e5ce0295899. It is distributed under the included Apache 2.0 license. The rest of the upstream library is not bundled.

The file is isolated in a Lake library named PhysLean. The bridge lives in PhysicsLib/Units.lean. The source pin makes the units integration reproducible without pulling the upstream documentation toolchain.

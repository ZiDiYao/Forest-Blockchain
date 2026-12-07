# forest-model

Shared, engine-independent data contracts. The initial scaffold provides object
and revision identifiers with transparent serialization.

Future creation manifests, mesh buffers, material descriptors, and snapshot
references belong here. Keep Bevy, QuickJS, storage, and network dependencies out
of this crate. The initial identifiers are not validated signatures or hashes.

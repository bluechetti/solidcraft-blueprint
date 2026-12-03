## #1678 - Remove the unreachable Machine dropdown

The workspace tabs switch modes through `LoadBuiltinMachine`. A Create
refusal for the mounted machine opens the active setup's Machine page.
Remove the old ribbon command and its dropdown because neither path uses it.

The Model and Project commands still open Recent, so keep its state and
layout. Keep the public `DropGeom::machine_width` method in `camcraft-ui-kit`
to avoid an API change for this UI cleanup. Bringing back the old dropdown
would require a new ribbon command, trigger, and menu tests.

# 0001: the directives are template expansions

6 December 2026.

## Context

The PHP package registers each opening, alternating and closing tag with `Blade::directive`, and the
handlers return PHP: `if (...) :`, `else:` and `endif;`. So `@elsedesktop` is a plain `else`.

oxblade offers two ways to add a conditional directive: `EnvironmentBuilder::condition`, which gives
`@name`, `@else<name>`, `@unless<name>` and `@end<name>`, and template directives that expand to other
template text.

## Decision

Template directives: the opening tag expands to `@if(...)` on a `mobile_detect::` helper, the alternating
tag to `@else`, the closing tag to `@endif`. That is the PHP design one for one.

## Consequences

- `@else…` is a plain `else`, as in PHP. `condition` re-evaluates the condition for `@else<name>`, so a
  false zero-argument condition would render neither branch.
- Any end tag closes any opening tag, generic `@else` and `@elseif` work inside the blocks, and there are
  no `@unless…` forms: all as in PHP.
- An argument on a tag is read by oxblade, where PHP ignores it. One oxblade cannot parse is a compile
  error (`directive.arguments` in `parity.toml`).
- The three helpers exist for templates too: `mobile_detect::is_mobile()`, `::is_tablet()` and `::is(key)`.
  They carry a checker signature, so `blade:check` type-checks them.

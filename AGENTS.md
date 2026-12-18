# Coding guidelines for AI agents

Apply these rules throughout the repository.
.
- Document methods, functions, properties, fields, enum variants, structs, enums,
  traits, and similar declarations, including private ones. Use Rust doc comments
  (`///`) in Rust and the language's documentation syntax elsewhere. Explain the
  purpose or behavior of each declaration without repeating its name.
- Prefer methods and associated functions in a struct's `impl` block over
  standalone functions whenever the functionality naturally belongs to that
  struct.
- Use traits to decouple complex components. Make each component depend on
  traits that describe the behavior it needs from its dependencies.
- In unit tests, use `mockall` to mock those dependencies through their traits
  and test the component in isolation.
- Use blank lines to separate logical steps within functions and methods and to
  group related declarations. Keep each documentation comment directly above
  the declaration or its attributes.

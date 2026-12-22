# AXS identity — preview 3 (candidate)

The graph is a pure single checked I64 operation over two already available positional inputs. No general type checker, effectful graph, lineage allocation or compiled artifact identity is provided yet.

Structural projection is AXC1 1.2 canonical JSON with keys effects, inputs, nodes, schema, unit. The schema is axs-preview-3. The sole node has args (ordered input indices 0 or 1), op and type. Inputs are ordered objects with kind I64, effects is empty, and type is the object {"err":{"kind":"ArithmeticError"},"kind":"Result","ok":{"kind":"I64"}}. The unit name is an ASCII identifier. Structural hash is H("axs.structural", projection bytes), without a final newline.

Normalized projection uses the same schema but omits unit (internal name in this preview). For checked.add and checked.mul only, sort the two input references by ascending index. These references denote already available values; this rule does not reorder evaluation. Preserve order for checked.sub and checked.div. No reassociation, distribution or effect reordering is authorized. Normalized hash is H("axs.normalized", normalized projection bytes). This is not a general semantic equivalence test.

The graph CLI emits an AXC1 canonical envelope with keys graph, normalized_hash, structural_hash. Neither hash includes the envelope or itself. This replaces the preview-2 graph output; hashes change because the schema and type representation change; consumers must update explicitly. The print CLI emits deterministic source with a trailing newline. Parsing that text must recover the same structural projection.

The current Rust types and private input references encode the fixed grammar, not a general type system. Public names, effectful nodes, persistent lineage and artifact identity require later specifications. No release or proof claim follows from these hashes.

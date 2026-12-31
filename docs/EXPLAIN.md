# Explaining Left on Read
## Two snapshots
Clap turns flags into typed fields. Option means the base can be missing. Result carries either a value or an error, and ? returns early on error. Git supplies object IDs so paths never become shell commands. One batch process per snapshot reads exactly the advertised bytes and the trailing newline. BTreeMap owns the source strings and keeps paths sorted. A move changes a path but keeps the same name.

## Parsing and resolution
Rayon splits files between workers. Each parser owns its tree. A Node borrows a tree and its byte offsets let us borrow text without copying a whole file. We first collect local values, then link relative imports and check calls. A BTreeMap makes iteration repeatable. The match expression chooses a grammar or expression case. Dynamic expressions keep their source for review.

## Calls and results
A lifetime ties a detected argument to the syntax tree it came from. Returning Vec allows one multiGet call to describe several saved names. The diff owns its results so it can outlive the trees. BTreeSet tracks exact exceptions and expiring keys. A read outranks a write. A delete alone cannot recover a value. Serde produces machine-readable data without constructing JSON by hand.

## Verdict and output
A BTreeMap collapses duplicate keys across the whole repo. For events we compare each direction so a publisher alone cannot stand in for a listener. A parse error downgrades a loss in that file. A separate broken file no longer suppresses a known rename. Warnings exit zero. Blocking changes exit one. Missing history exits two. Serialize derives the code for JSON. The sandbox formatter escapes control characters before printing a command.

## Running your own defence

Start at the fixture test. It builds two commits, invokes the real executable and compares the process status and JSON verdict. Run demo/replay.sh and trace the cart key from the file reader into the diff. The fallback succeeds because either side of a nullish expression is visited by the parser. That is syntactic evidence, so a reviewer still needs to check the runtime branch.

The build container has the compiler. COPY --from transfers the compiled executable to the smaller Git image. The Git configuration trusts the single mounted /work path. SHA-256 pins the manifest selected by the Check. Validation checks YAML locally. A no-network Docker run verifies the mounted repository locally. Only a hosted result proves that the organization's VM started it.

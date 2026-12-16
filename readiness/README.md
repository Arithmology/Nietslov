# The record is in the change

Nietslov · 16 December 2026 · [Try the machine](change.html) · [Break the handoff](experiment.html) · [Proof and reproduction](METHOD.md) · [Milfoil replay](replay.json)

**A part can make the record available by becoming unable to change again until its partner has acted on it.** This removes the need to check a clock or test a separate readiness flag. In the smallest example we found, no single recurring state even identifies the record.

The previous machine could recover one of four inputs when updates happened in the order XYXX. With the order hidden and four fair independent choices, X's final state retained about 0.023 bits. A stronger negative result emerged this time. Without timing information, every possible history of X's own observations is consistent with all four original inputs. No cleverer local test can fix that machine.

## A different arrangement

Two identical parts X and Y use a single [lookup table](compact.json). Each can attempt to update at any moment. They can try together. X starts in H and Y starts with one of four input values. After the first change, the record circulates indefinitely.

For input A the actual changes begin like this. Read the first letter of each pair as X.

    HA → UA → BA → BU → AU → AB → UB → UA → …

At UA, only X can change. When X goes from U to B, only Y can change. X can now try a million times and B will remain. When Y finally responds, it changes from A to U, which makes the next change of X possible. No timeout or acknowledgement message is needed.

Now forget the position in the cycle. Seeing U alone leaves inputs A and C possible. Seeing B alone leaves A and B possible. **Seeing U change to B identifies A uniquely.** Even knowing just the two endpoints, without their order, is sufficient. The same holds for every change in every one of the four repeating patterns.

| Original input | First change of X | Next change of X | Response of Y |
|---|---|---|---|
| A | H → U | U → B | A → U |
| B | H → V | V → C | B → V |
| C | H → U | U → D | C → U |
| D | H → V | V → A | D → V |

With equally likely inputs and uniformly sampled positions in the repeating patterns, Milfoil gives **one bit for a snapshot of one part and two bits for a change**. The first move from H is the sole preparatory exception. The two parts never calculate these quantities or decode an input name.

## What emerged and what remains supplied

We searched for small, persistent exchanges that survive delays. The smallest ones forced a triangle of three possible local states. Distinct records cannot share an edge of those triangles. The consequence is that each change belongs to exactly one record. This uniqueness was derived after the search.

The model supplies distinct states, a shared interaction law, a starting arrangement and atomic updates. Continued progress requires that neither part be denied opportunities forever. We chose the search conditions. The result establishes a way to **use a record without deciding when to read it**. It leaves open how the interaction law itself could arise, or how the machine could judge that the quantity recorded is true of an external world.

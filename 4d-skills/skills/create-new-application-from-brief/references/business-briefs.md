# Business Briefs

Choose one brief per run. Each is a fictional back-office business with one
bounded vertical slice, a distinctive interaction opportunity and a concrete
user acceptance scenario. The visual directions are suggestions, not designs
the agent must copy. All briefs inherit the challenge's Git, sample data,
tutorial, English/localisation, compilation, independence and deadline gates.
Use synthetic names and records; do not connect live systems or make real
payments. Cross-run comparisons must record environment and scope differences.

## 1. Repair cafe: the repair journey

A community repair cafe loses track of devices, promised dates and parts.
Build an intake-to-ready workflow for a coordinator: register an item,
record diagnosis and parts, advance its repair state and produce a pickup
summary. Consider an illustrated repair bench with age/status cards and
an expandable item history instead of a spreadsheet.

**Acceptance:** Using samples with 8 jobs and 3 overdue promises, diagnose
one awaiting job, add a part and mark it ready; after reopening, its history
and pickup summary agree, and the overdue count reflects the change.
**Defer:** Payment processing, supplier ordering and hardware diagnostics.
**Learning focus:** State transitions, derived counts and readable history.

## 2. Costume rental: wardrobe logistics

A small theatre rents costumes to productions and needs to prevent double
booking. Build reservation, checkout and return for costumes grouped into
outfits. Consider a visual wardrobe with silhouettes, availability ribbons
and a timeline that makes conflicting dates obvious.

**Acceptance:** Reserve an outfit for a sample production, reject an
overlapping reservation for the same garment, check it out and return one
piece damaged; availability and the outstanding-items report stay correct.
**Defer:** Deposits, online booking and barcode hardware.
**Learning focus:** Date intervals, partial returns and conflict feedback.

## 3. Coffee roastery: batch traceability

A micro-roastery tracks green beans, roast batches and wholesale allocations
in disconnected notebooks. Build one batch from ingredient lots to packed
units and allocation. Consider a roast-card studio with linked provenance
and an inventory flow diagram.

**Acceptance:** With 20 kg available in a sample lot, create a roast consuming
5 kg and yielding 4 kg, pack sixteen 250 g bags and allocate ten; lot,
yield and remaining-bag reports reconcile after reopening. Reject allocations
above the remaining stock.
**Defer:** Roaster telemetry, purchasing and regulatory certification.
**Learning focus:** Units, reconciliation and transactional stock changes.

## 4. Art gallery: consignment stories

An independent gallery manages artist consignments, exhibitions and sold
works. Build artwork intake, placement into an exhibition and a recorded
sale with a commission statement. Consider an image-led exhibition wall
whose cards reveal provenance and financial details.

**Acceptance:** Place two sample artworks into an exhibition, sell one
for USD 1,000 with 30% gallery commission and show USD 700 artist proceeds;
the statement and available-work count remain correct after reopening.
Reject a second sale of the sold work.
**Defer:** Payment capture, tax filing and authenticity claims.
**Learning focus:** Visual browsing backed by real state and exact money.

## 5. Bicycle workshop: capacity cockpit

A bike shop promises completion dates without seeing mechanic capacity.
Build a service-job queue, assignment to a mechanic/day and completion.
Consider a day-plan board with work-duration blocks, bottleneck cues and
an expandable bike service card.

**Acceptance:** On a sample day with a mechanic's 240-minute capacity,
schedule 90- and 120-minute jobs, then warn before adding a 60-minute job;
reschedule that job and complete another. The remaining-capacity report
matches the stored schedule.
**Defer:** Parts procurement, real notifications and payroll.
**Learning focus:** Capacity arithmetic and deliberate exception handling.

## 6. Flower studio: event recipe board

A florist assembles arrangements for events but cannot reconcile stems
and deadlines. Build an event order, a reusable arrangement recipe and a
preparation checklist. Consider a colorful composition canvas linked to
ingredient quantities, not a decorative mood board alone.

**Acceptance:** Order twelve arrangements needing three roses and two
eucalyptus stems each; show demand of 36 and 24 respectively, flag a rose
shortage against sample stock of 30, then reduce the order to ten and verify
the shortage clears. Preserve the revised order after reopening.
**Defer:** Supplier APIs, invoicing and route optimisation.
**Learning focus:** Recipe multiplication and live shortage calculations.

## 7. Wildlife rescue: care handover

A fictional rescue centre needs clearer daily handovers for animals and
enclosures. Build intake, enclosure assignment and non-medical care-task
completion. Consider an enclosure map and a calm shift-handover ribbon
with species-aware illustration and text status cues.

**Acceptance:** Assign a sample intake to an enclosure with capacity two,
reject a third occupant, complete a feeding task and produce a handover
showing remaining tasks and current occupancy after reopening.
**Defer:** Veterinary diagnosis, medication recommendations and live animal
tracking; this is a scheduling demo, not a clinical system.
**Learning focus:** Capacity constraints and safety-conscious scope boundaries.

## 8. Independent publisher: editorial constellation

A small publisher tracks manuscripts, editing rounds and release readiness.
Build submission intake, an editing checklist and a publication-readiness
summary. Consider a constellation of manuscripts grouped by stage, with a
document-like editorial brief alongside the working checklist.

**Acceptance:** Move a sample manuscript through editing, prevent marking
it release-ready while a required proof task is open, complete that task
and export a readiness brief whose status agrees after reopening.
**Defer:** AI writing, external document collaboration and distribution.
**Learning focus:** Completion gates and rich operational documents.

## 9. Tool library: circular inventory

A neighbourhood tool library lends equipment and needs to manage overdue
returns and maintenance holds. Build member checkout, return and inspection.
Consider a shelf view with tool silhouettes, loan-duration rings and a
distinct maintenance lane.

**Acceptance:** Checkout two sample tools, reject checkout of a tool on
maintenance hold, return one with a failed inspection and verify it cannot
be lent again. The overdue and available-tool summaries match known dates.
**Defer:** Membership billing, identity verification and physical locks.
**Learning focus:** Availability policies, repeat actions and date fixtures.

## 10. Film location agency: scouting atlas

A location agency juggles candidate sites, client briefs and provisional
holds. Build a production shortlist and site hold workflow. Consider an
offline illustrated atlas or photo contact sheet with filterable amenities
and linked availability; a live map is not required.

**Acceptance:** Filter six sample locations for wheelchair access and a
minimum capacity, shortlist two, place a hold and reject an overlapping
hold for the same location. Produce a client shortlist report with the
same amenities and availability as the stored records.
**Defer:** Geocoding, contract signing and permissions certification.
**Learning focus:** Combined filters and persistence behind visual selections.

## 11. Community kitchen: production pulse

A community kitchen prepares meal batches for pickup partners and loses
visibility of portions and handover. Build batch planning, portion allocation
and pickup confirmation. Consider a production pulse board with portion
stacks and a clear handover timeline.

**Acceptance:** Plan a 100-portion sample batch, allocate 40 and 35 portions
to partners and reject another 30; confirm the first pickup and report
planned, allocated, collected and unallocated totals without conflating them.
**Defer:** Nutritional advice, food-safety certification and live delivery.
**Learning focus:** Distinct aggregate meanings and allocation invariants.

## 12. Furniture restoration: material narrative

A restoration studio needs to connect client pieces, treatment stages,
photos and estimates. Build intake, a staged work plan and an estimate-to-
completion summary. Consider a before/after workbench with a material palette
and a chronological treatment strip.

**Acceptance:** Create a plan with 2 hours at USD 50/hour and USD 30 materials;
show a USD 130 estimate, record an additional hour and report USD 180 actual
cost while preserving the original estimate. Save, reopen and verify the
stage history and comparison.
**Defer:** Payment collection, accounting integration and automated appraisal.
**Learning focus:** Planned-versus-actual values and durable design history.

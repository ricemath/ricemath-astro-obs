# Office web add-in plan: AstroObs canary

Status: partial. External facts are unverified. Do not use this document to
create an account, buy a service, or submit an offer.

## Purpose

Plan public hosting and store submission for the existing AstroObs Office.js
package. Use AstroObs to test a process that other ricemath libraries can use.
Keep the library functions and the owner's earlier decisions unchanged.

This offline run cannot complete the plan. It has no saved Microsoft sources,
provider price lists, or evidence of demand from Excel users in this niche.
The two required business and licensing documents are also absent from this
checkout. A source request accompanies this draft.

## What the repository establishes

[The Excel guide](excel.md#install) describes an Office.js and WebAssembly add-in
and a separate native XLL. The Office.js package already exists. Do not write
its functions again.

[The manifest](../excel/manifest.xml) has add-in ID
`79b09b40-ec8d-4863-9f3a-8c2371b0ea61`, version `0.1.1.0`, and namespace
`ASTROOBS`. It requests `CustomFunctionsRuntime 1.1` and `SharedRuntime 1.1`.
Its URLs use `https://localhost:3000/`. Those URLs are local test placeholders.
They do not identify a public host.

The guide gives these local checks and build steps:

```sh
node excel/tools/addin.mjs functions-json --check
node excel/tools/addin.mjs check-manifest
node excel/tools/addin.mjs build target/excel/dist
```

Build the WebAssembly module first, as the guide directs. A successful static
asset build alone does not prove that the WebAssembly module is present.
The guide says that the gate does not run the online manifest validator or
open Excel. Public hosting and store acceptance therefore remain unproved.

## Owner directions: evidence needed before use

These are checkpoints for the final directions. They are not verified Partner
Center instructions. Exact Microsoft page names, links, account costs, and
eligibility rules must come from current source text before this section can
be used. No Microsoft policy claim below is treated as established.

1. Identify the proposed legal publisher.

   Check: UNVERIFIED. Confirm whether an individual, sole proprietor, or company
   can enrol in the required programme. Record the identity documents for each
   eligible choice. The owner must choose the legal identity before enrolment.

2. Identify the proposed Microsoft work account.

   Check: UNVERIFIED. Confirm tenant requirements, account ownership, and any
   cost. Do not create an account during this planning task.

3. Confirm the Partner Center enrolment route for an Office add-in.

   Check: UNVERIFIED. Obtain the current Microsoft page names and programme
   names. Confirm whether separate programme enrolments are required.

4. Review the required agreements.

   Check: UNVERIFIED. Obtain the current agreement names and identify the person
   who can accept them for the publisher. Do not accept an agreement here.

5. Confirm the publisher verification process.

   Check: UNVERIFIED. Obtain the required records, expected time, and failure
   recovery steps. Do not treat the task's reported time as verified.

6. Confirm how to create an Office add-in offer.

   Check: UNVERIFIED. Obtain the exact dashboard page and offer type. Do not
   create or submit an offer during this task.

7. Confirm whether the selected payment route needs payout and tax profiles.

   Check: UNVERIFIED. Complete this direction only after the owner selects a
   revenue route and current Microsoft rules establish the requirement.

## Technical release work still to specify

Select a public HTTPS host only after its price, commercial-use terms, bandwidth
limits, and support for WebAssembly files are checked. Compare the provider's
included hostname with a paid domain. Do not assume a free tier permits this use.

The final plan must explain the production manifest URLs and asset layout. It
must check the current Microsoft requirements for privacy, support, terms, icons,
screenshots, validation, review time, and updates. None of those requirements has
been verified in this run. Do not describe the local manifest check as store
validation. Do not assume a native XLL signing process applies to a web add-in.

## Cost register: incomplete

Amounts below are unknown, not zero. The final cost table needs dated evidence.

| Item | Amount in USD | Payee | Frequency | Evidence needed |
|---|---|---|---|---|
| Public hosting | Unknown | Selected host | Monthly or usage-based; unverified | Price and commercial-use limits |
| Domain | Unknown | Registrar, if selected | Renewal period unverified | Registration and renewal prices |
| HTTPS certificate | Unknown | Host or certificate provider | Unverified | Included certificate and renewal terms |
| Partner Center enrolment and listing | Unknown | Microsoft, if charged | Unverified | Current programme fees |
| Signing certificate | Need and price unknown | Certificate provider, if needed | Unverified | Web add-in signing requirement |
| Microsoft transaction fee | Unknown | Microsoft | Per sale, if applicable | Current SaaS fee and exclusions |
| Own payment processing | Unknown | Selected processor | Per sale and any fixed charge | Percentage, fixed fee, currency fees |
| Tax | Jurisdiction-dependent; unknown | Relevant tax authority | Per transaction or filing period | Publisher identity and customer location |
| Bank and payout fees | Unknown | Processor or bank | Per payout or account period | Country, currency, and payout terms |
| Licence service | Unknown | Host and operator | Setup work plus recurring operation | Architecture, support, and cost estimate |
| Refunds and disputes | Unknown | Customer or processor | Per event | Refund and dispute terms |

## The USD 1 question: no verified business verdict yet

A positive return cannot be established from the available evidence. Do not
approve a paid launch from this draft. The following arithmetic is a model,
not a quotation of Microsoft or processor prices.

Let `p` be the sale price, `r` the fee fraction, `f` the fixed fee per sale,
`v` other seller costs per sale, and `F` the fixed monthly cost. Define `p` as
seller revenue before those fees, excluding tax collected for a tax authority.
The contribution per sale is `c = p * (1 - r) - f - v`.
For `c > 0`, monthly operating break-even is `ceil(F / c)` sales. For `c <= 0`
and positive fixed costs, no sales count breaks even. A positive profit needs
revenue above break-even. Setup work and the owner's time require a separate
recovery allowance.

| Route | Price per library | Fixed monthly cost | Fee per sale | Licence work | Break-even |
|---|---|---|---|---|---|
| A: free add-in | USD 0 | Host cost unknown | No sale | No paid licence service | No sales revenue can recover a positive cost |
| B: Marketplace SaaS licence | USD 1 hypothesis | Unknown | Microsoft rate and other charges unverified | SaaS entitlement and fulfilment design unverified | Cannot calculate until fees and costs are sourced |
| C: own billing with licence check | USD 1 hypothesis | Unknown | Processor percentage plus fixed amount unverified | Entitlement storage, checks, recovery, refunds, and support | Cannot calculate until fees and costs are sourced |
| D: one-off sale outside Excel | USD 1 hypothesis | Unknown | Seller platform or processor fees unverified | Delivery and support; licence enforcement still a design choice | Cannot calculate until fees and costs are sourced |

At USD 1, even a fee-free sale contributes at most USD 1 before other costs.
Thus USD 10 of monthly fixed cost needs at least 10 such sales to cover that
cost; it needs more when fees reduce the contribution. These are arithmetic
examples, not provider prices or a demand forecast. Ten sales can mean ten
buyers of one library or one buyer of ten libraries. A library count alone does
not establish revenue. No evidence here establishes what niche Excel users will
pay, the number of buyers, or a viable price.

The required starting points, `ricemathplan/21-business-model.md` and
`ricemathplan/04-licensing-and-provenance.md`, are absent. No change to their
pricing or licensing conclusions can be proposed until their text is available.

## Risks and owner decisions

The repository plan states `MIT OR Apache-2.0` for this library, and
[the Excel package](../excel/package.json) declares the same licence. This does
not establish the licence or provenance of every future ricemath library.
Check each library before using a common sales plan. Obtain the missing
licensing notes before making a legal conclusion about paid distribution.

The task reports an earlier owner decision that the libraries are free. Keep
that decision in effect. Paid routes are comparisons only. Any change needs an
explicit owner decision. Legal identity, accounts, payments, and submission
also remain owner actions. This task creates none of them.

A paid plan must identify who handles refunds, support, tax collection, tax
filings, and sales across countries. Those duties depend on the seller's
jurisdiction and payment model. They are unresolved here.

## Recommendation and follow-up titles

NO-GO for account creation, paid launch, or store submission on this evidence.
This is an evidence limit, not a conclusion that an Office add-in cannot work.
The cheapest next step is to obtain current source text and the missing business
and licensing notes. Complete this plan before selecting a host or revenue route.

Potential follow-up task titles, subject to the completed plan and owner choices:

- Verify publisher eligibility and complete the Office add-in plan — m
- Prepare public canary hosting and production manifest — m
- Prepare store listing, privacy, support, and terms materials — m
- Validate the canary in supported Excel hosts — m
- Prepare an owner-run Partner Center submission checklist — s

No follow-up task has been filed. No account, payment, deployment, or submission
has been made.

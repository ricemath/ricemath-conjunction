fn=[("apsis_gap_batch","Tells you the height gap of many orbit pairs in one call. Use it to screen a long list of pairs.","apsis_gap","a1: &[T], e1: &[T], a2: &[T], e2: &[T], out: &mut [Result<T, Error>]","the slices of the semi-major axes and eccentricities of both orbits"),
("encounter_duration_batch","Tells you how long many passes stay inside a screening sphere, in one call. Use it to screen a long list of passes.","encounter_duration","miss: &[T], speed: &[T], d: &[T], out: &mut [Result<T, Error>]","the slices of miss distances, speeds and sphere radii"),
("mahalanobis_2d_batch","Tells you the miss distance in standard deviations for many encounters, in one call. Use it to judge a long list of misses.","mahalanobis_2d","e: &[Encounter<T>], out: &mut [Result<T, Error>]","the slice of encounters")]
fp=open('docs/pages/functions.md').read()
body=""; rd=""; idx=""
for n,pw,base,sig,ins in fn:
    body+=f"### {n}\n\n**In plain words:** {pw}\n\n**Inputs:**\n- {ins[0].upper()+ins[1:]}, all of the same length as `out`.\n- `out`: the slice that gets one result for each lane.\n\n**Result:** Each lane of `out` holds the result or the error of `{base}`. The bits are the same as the scalar function.\n\n**It fails when:** a slice length differs from the first one (`BatchError`, and nothing is written). A lane with a bad input holds the error of `{base}`.\n\n**Method:** It calls `{base}` for each lane, in chunks of at most 64 lanes.\n\n"
body+="### batch_kernel\n\n**In plain words:** Tells you the name of the code that runs the batch functions. Use it to see which kernel is active.\n\n**Result:** The text `scalar`.\n\n**It fails when:** it never fails.\n\n**Method:** It returns a fixed text.\n\n"
fp=fp.replace("---\n**[justanyone",body+"---\n**[justanyone",1)
open('docs/pages/functions.md','w').write(fp)
r=open('README.md').read()
for n,pw,base,sig,ins in fn:
    idx+=f"- [`{n}`](#{n}): `{base}` for many lanes in one call.\n"
    rd+=f"### `{n}`\n\n**In plain words:** {pw}\n\n**Call:**\n\n```rust\npub fn {n}<T: Float>({sig}) -> Result<(), BatchError>\n```\n\n**Inputs:**\n\n| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n| inputs | `&[T]` | as `{base}` | {ins[0].upper()+ins[1:]}. | All of the same length as `out`. |\n| `out` | `&mut [Result<T, Error>]` | none | One result for each lane. | Same length as the inputs. |\n\n**Result:** `Ok(())`. Each lane of `out` holds the result or the error of `{base}`, with the same bits.\n\n**Errors:**\n\n- `BatchError`: a slice length differs from the first one. Nothing is written. Give slices of one length.\n\n**Example:**\n\nSee the example in the Rust docs of `{n}`.\n\n**Method:** It calls `{base}` for each lane, in chunks of at most 64 lanes.\n\n"
idx+="- [`batch_kernel`](#batch_kernel): the name of the batch kernel.\n"
rd+="### `batch_kernel`\n\n**In plain words:** Tells you the name of the code that runs the batch functions. Use it to see which kernel is active.\n\n**Call:**\n\n```rust\npub const fn batch_kernel() -> &'static str\n```\n\n**Inputs:** none.\n\n**Result:** The text `scalar`.\n\n**Errors:** none.\n\n**Example:**\n\nSee the example in the Rust docs of `batch_kernel`.\n\n**Method:** It returns a fixed text.\n\n"
r=r.replace("how long a pass stays inside a screening sphere.\n","how long a pass stays inside a screening sphere.\n"+idx,1)
r=r.replace("\n## Errors\n","\n"+rd.rstrip("\n")+"\n\n## Errors\n",1)
open('README.md','w').write(r)
line="The batch functions are in the Rust library only.\n\nNot in this language: apsis_gap_batch, encounter_duration_batch, mahalanobis_2d_batch, batch_kernel\n\n"
for p in "python/README.md wasm/js/README.md go/README.md docs/c-api.md docs/perl.md docs/matlab.md docs/excel.md".split():
    t=open(p).read()
    assert "## Release notes" in t,p
    t=t.replace("## Release notes",line+"## Release notes",1)
    open(p,'w').write(t)

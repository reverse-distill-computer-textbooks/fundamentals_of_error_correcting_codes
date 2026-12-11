# Fundamentals of Error-Correcting Codes: study guide

An independent companion to **W. Cary Huffman and Vera Pless, Cambridge University Press, 2003**, [DOI 10.1017/CBO9780511807077](https://doi.org/10.1017/CBO9780511807077). The [publisher’s printed contents](https://assets.cambridge.org/97805211/31704/toc/9780521131704_toc.pdf) fix the order and numbering, including the nested sections. These are original notes, worked calculations and self-checks, not a copy of the book, figures or exercises. The [license](LICENSE) covers only this repository’s original material.

Open [Start here](start.md) or the [chapter index](CHAPTERS.md). For a searchable reader, run `python3 -m http.server 8000` and open [localhost:8000](http://localhost:8000/). The reader uses pinned CDN dependencies; raw notes and both labs are independent of them. GitHub Pages is not enabled by this guide.

### Reproduce the labs

Python 3.10+ and Rust, edition 2021. No external packages.

```sh
python3 -m unittest discover -s tests -v
out=$(mktemp -d)
for lab in golay soft_parity; do
  python3 "examples/python/$lab.py" || exit 1
  rustc --edition=2021 --test "examples/rust/$lab.rs" -o "$out/$lab-test" &&
    "$out/$lab-test" || exit 1
  rustc --edition=2021 "examples/rust/$lab.rs" -o "$out/$lab" &&
    "$out/$lab" || exit 1
done
```

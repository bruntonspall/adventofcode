import marimo

__generated_with = "0.26.0"
app = marimo.App(width="medium")


@app.cell
def _():
    import marimo as mo
    import collections
    import functools

    return collections, functools, mo


@app.cell(hide_code=True)
def _(mo):
    mo.md(r"""
    Our problem today is to find the three most common numbers in a list, and then multiply them together.  The colllections.Counter class can turn a list into a dictionary like counter, and has a most_common(n) function as well, so this is very very simple.

    First we'll take the example data, and then we will multiply them together and check that we get 186276.
    """)


@app.cell
def _(collections, functools):
    example = [57,
    57,
    55,
    57,
    76,
    78,
    57,
    45,
    43,
    78,
    43,
    76,
    43,
    78,
    57,
    45,
    57,
    76,
    43,
    43,
    76
    ]

    c = collections.Counter(example)
    functools.reduce(lambda a,b: a*b, [a for (a,_) in c.most_common(3)], 1)

    return (c,)


@app.cell(hide_code=True)
def _(mo):
    mo.md(r"""
    Great, let's do that on our test data, which is in the data directory as day1.txt.
    We use our standard pattern of readlines, and we'll strip newlines and then convert to integers.
    """)


@app.cell
def _(collections, functools):
    lines = [int(line.strip()) for line in open('data/day1.txt').readlines()]
    container = collections.Counter(lines)
    functools.reduce(lambda a,b: a*b, [a for (a,_) in container.most_common(3)], 1)

    return (container,)


@app.cell(hide_code=True)
def _(mo):
    mo.md(r"""
    Great, now we are onto part two, where we want the 3 least most common items.  This is just the last 3 items in the list of most common, which in python format is items -3, -2, and -1.  Our example should add up to 193050
    """)


@app.cell
def _(c, functools):
    functools.reduce(lambda a,b: a*b, [a for (a,_) in c.most_common()[-3:]], 1)


@app.cell(hide_code=True)
def _(mo):
    mo.md(r"""
    And on the real data...
    """)


@app.cell
def _(container, functools):
    functools.reduce(lambda a,b: a*b, [a for (a,_) in container.most_common()[-3:]], 1)


if __name__ == "__main__":
    app.run()

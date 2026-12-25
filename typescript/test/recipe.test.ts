import {it, expect} from "vitest";
import {CooklangParser} from "../index.js";


it("reads interpreted metadata", async () => {
    const input = `
---
title: Some title
description: Some description
tags: tag1,tag2
author: Author
source:
    name: wiki
    url: https://wikipedia.com
course: dinner
time: 3h 12min
servings: 23
difficulty: hard
cuisine: norwegian
diet: true
image: example.png
locale: en_US
custom1: 44
custom2: some string
---
    `;

    const parser = new CooklangParser();
    const recipe = parser.parse(input)[0];
    expect(recipe.title).toEqual("Some title");
    expect(recipe.description).toEqual("Some description");
    expect(recipe.tags).toEqual(new Set(["tag1", "tag2"]));
    expect(recipe.author).toEqual({name: "Author", url: null});
    expect(recipe.source).toEqual({name: "wiki", url: "https://wikipedia.com"});
    expect(recipe.course).toEqual("dinner");
    expect(recipe.time).toEqual(192);
    expect(recipe.servings).toEqual(23);
    expect(recipe.difficulty).toEqual("hard");
    expect(recipe.cuisine).toEqual("norwegian");
    expect(recipe.diet).toEqual(true);
    expect(recipe.images).toEqual("example.png");
    expect(recipe.locale).toEqual(["en", "US"]);
    expect(recipe.custom_metadata.get("custom1")).toEqual(44);
    expect(recipe.custom_metadata.get("custom2")).toEqual("some string");
});

it("reads data", async () => {
    const input = `
---
title: Some title
---
A step. @ingredient #ware ~timer{2min}
    `;

    const parser = new CooklangParser();
    const recipe = parser.parse(input)[0];
    expect(recipe.rawMetadata).toEqual(new Map([
        ["title", "Some title"],
    ]));
    expect(recipe.sections[0].content[0].type).toEqual("step");
    expect(recipe.ingredients[0].name).toEqual("ingredient");
    expect(recipe.cookware[0].name).toEqual("ware");
    expect(recipe.timers[0].name).toEqual("timer");
    expect(recipe.inlineQuantities).toEqual([]);
});

it("throws the parse error for a recipe that does not parse", () => {
    const parser = new CooklangParser();
    expect(() => parser.parse("Add @{} to the pan.")).toThrowError(/Invalid ingredient name/);
    expect(() => parser.parse("#pan{%}")).toThrowError(Error);
});

it("keeps parsing after repeated parse errors", () => {
    const parser = new CooklangParser();
    for (let i = 0; i < 2000; i++) {
        expect(() => parser.parse("Add @{} to the pan.")).toThrowError(Error);
    }
    const [recipe] = parser.parse("Add @salt.");
    expect(recipe.ingredients[0].name).toEqual("salt");
    expect(new CooklangParser().parse("Add @salt.")[0].ingredients.length).toEqual(1);
});

"use strict";

/*
 * Step cards for mdBook.
 *
 * Wraps each numbered step in a <section class="step-card">, which steps.css
 * draws as a card with the step heading as its title bar. A step is a "###"
 * heading whose text starts with a number and a full stop, optionally after a
 * capital letter: "### 1.", "### S1.", "### C1.". It can sit in any section
 * of a page, and every step gets the same card.
 *
 * A card holds its heading and everything after it, up to the next step, the
 * next h1 or h2, or the page break mdBook's print page puts between chapters.
 * The print page holds every chapter in one <main>, so without that last stop
 * the last card of a chapter would take in the start of the next one.
 *
 * mdBook renders a page as flat siblings inside <main>, so this only moves
 * existing elements. It can run before or after other scripts that wrap code
 * blocks: moving an element keeps its event listeners.
 */

const STEP_HEADING_PATTERN = /^[A-Z]?\d+\./;
const STEP_CARD_CLASS = "step-card";

function endsCard(node) {
  if (node.tagName === "H1" || node.tagName === "H2") {
    return true;
  }

  // mdBook's print page separates chapters with this element. mdBook 0.5.4
  // emits it whatever [output.html.print] page-break is set to.
  return node.tagName === "DIV" && node.style.breakBefore === "page";
}

function isStepHeading(node) {
  return node.tagName === "H3" && STEP_HEADING_PATTERN.test(node.textContent.trim());
}

function initializeStepCards() {
  for (const main of document.querySelectorAll("main")) {
    let card = null;

    for (const node of [...main.children]) {
      if (isStepHeading(node)) {
        card = document.createElement("section");
        card.className = STEP_CARD_CLASS;

        if (node.id) {
          card.setAttribute("aria-labelledby", node.id);
        }

        node.before(card);
      } else if (endsCard(node)) {
        card = null;
      }

      if (card) {
        card.append(node);
      }
    }
  }
}

try {
  initializeStepCards();
} catch (error) {
  console.error("Step cards could not be initialized.", error);
}

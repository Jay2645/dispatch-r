# A11Y Project checklist

This is a checklist reproduced from the
[A11Y Project website.](https://www.a11yproject.com/checklist/) You can
also get it in JSON form from their
[GitHub](https://github.com/a11yproject/a11yproject.com/blob/db739f2bdb7cbfcde2f63a6a205b5a3c697c5434/src/_data/checklists.json),
where it is licensed under the Apache 2.0 license.

This checklist applies to everything: what we build, mockups, our
documentation, and even our source code. The checklist focuses on web
development and uses many web development terms/references; when things do
not translate 1:1 we always choose or create the closest equivalent
functionality. For example, we likely will not have an autocomplete that
works in phone numbers, but we will have results that search and filter
through rolling stock - that is something that should have autocomplete
applied to it. Autocomplete there predicts and filters ahead of time what the user
sees, while still allowing for a new input.

## Content

- Use plain language and avoid figures of speech, idioms, and
  complicated metaphors.
  [Write content at an 8th grade reading level.](https://datayze.com/readability-analyzer.php)
- Make sure that `button`, `a`, and `label` element content is unique and
  descriptive. Terms like "click here" and "read more" do not provide any
  context. Some people navigate using a list of all buttons or links on a
  page or view. When using this mode, the terms indicate what will happen if
  navigated to or activated.
- Use left-aligned text for left-to-right (LTR) languages, and right-aligned
  text for right-to-left (RTL) languages. Centered-aligned or justified text
  is difficult to read.

## Global code

<!-- vale DispatchR.SerialComma = NO -->
- Validate your HTML. [Valid HTML](https://validator.w3.org/nu/) helps to
  provide a consistent, expected experience across all browsers and assistive
  technology.
  <!-- vale DispatchR.SerialComma = YES -->
- Use a `lang` attribute on the `html` element. This helps assistive
  technology such as screen readers to pronounce content correctly.
- Provide a unique `title` for each page or view. The `title` element,
  contained in the document's `head` element, is often the first piece of
  information announced by assistive technology. This helps tell people what
  page or view they are going to start navigating.
- Ensure that viewport zoom is not disabled. Some people need to increase
  the size of text to a point where they can read it. Do not stop them from
  doing this, even for web apps with a native app-like experience. Even
  native apps should respect Operating System settings for resizing text.
- Use landmark elements to indicate important content regions.
  [Landmark regions](https://www.w3.org/TR/wai-aria-practices/examples/landmarks/HTML5.html)
  help communicate the layout and important areas of a page or view, and can
  allow quick access to these regions. For example, use the `nav` element to
  wrap a site's navigation, and the `main` element to contain the primary
  content of a page.
- Ensure a linear content flow. Remove `tabindex` attribute values that
  aren't either 0 or -1. Elements that are inherently focusable, such as
  links or button elements, do not require a tabindex. Elements that are not
  inherently focusable should not have a tabindex applied to them outside of
  very specific use cases.
- Avoid using the `autofocus` attribute. People who are blind or who have low
  vision may be disoriented when focus is moved without their permission.
  Additionally, autofocus can be problematic for people with motor control
  disabilities, as it may create extra work for them to navigate out from
  the autofocused area and to other locations on the page/view.
- Allow extending session timeouts. If you cannot remove session timeouts
  altogether, then let the person using your site easily turn off, adjust, or
  extend their session well before it ends.
- Remove `title` attribute tooltips. The `title` attribute has numerous
  issues, and should not be used if the information provided is important for
  all people to access. An acceptable use for the `title` attribute would be
  labeling an `iframe` element to indicate what content it contains.

## Keyboard

- Make sure there is a visible focus style for interactive elements that are
  navigated to via keyboard input. Can a person navigating with a keyboard,
  [switch](https://axesslab.com/switches/), voice control, or screen reader
  see where they currently are on the page?
- Check to see that keyboard focus order matches the visual layout. Can a
  person navigating with a keyboard or screen reader move around the page in
  a predictable way?
- Remove invisible focusable elements. Remove the ability to focus on
  elements that are not presently meant to be discoverable. This includes
  things like inactive drop down menus, off screen navigations, or modals.

## Images

- Make sure that all `img` elements have an `alt` attribute. `alt` attributes
  (alt text) give a description of an image for people who may not be able to
  view them. When an `alt` attribute isn't present on an image, a screen
  reader may announce the image's file name and path instead. This fails to
  communicate the image’s content.
- Make sure that decorative images use null `alt` (empty) attribute values.
  Null `alt` attributes are also sometimes known as empty `alt` attributes.
  They are made by including no information between the opening and closing
  quotes of an `alt` attribute. Decorative images do not communicate
  information that is required to understand the website's overall meaning.
  Historically they were used for flourishes and
  [spacer gif](https://en.wikipedia.org/wiki/Spacer_GIF) images, but tend
  to be less relevant for modern websites and web apps.
  <!-- vale DispatchR.SerialComma = NO -->
- Provide a text alternative for complex images such as charts, graphs, and
  maps. Is there a plain text which lists points on the map or sections of a
  flowchart? Describe all visible information. This includes graph axes,
  data points and labels, and the overall point the graphic is communicating.
  <!-- vale DispatchR.SerialComma = YES -->
- For images containing text, make sure the alt description includes the
  image's text. For example, the FedEx logo should have an alt value of
  "FedEx."

## Headings

- Use heading elements to introduce content. Heading elements construct a
  document outline, and should not be used for purely visual design.
- Use only one `h1` element per page or view. The `h1` element should be used
  to communicate the high-level purpose of the page or view. Do not use the
  `h1` element for a heading that does not change between pages or views (for
  example, the site's name).
- Heading elements should be written in a logical sequence. The order of
  heading elements should descend, based on the "depth" of the content. For
  example, a `h4` element should not appear on a page before the first `h3`
  element declaration. A tool such as
  [headingsMap](https://www.a11yproject.com/resources/#headingsmap) can help
  you evaluate this.
- Don't skip heading levels. For example, don't jump from a `h2` to a `h4`,
  skipping a `h3` element. If heading levels are being skipped for a
  specific visual treatment, use CSS classes instead.

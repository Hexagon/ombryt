{#- The front page as markdown, for llms.txt, the markdown version of the page and the search. A section's own part is in
    section-<type>.md. Buttons that lead to another part of the page are left out. -#}
{%- if hero.title and hero.title != title or hero.tagline %}**{{ hero.title or title }}**{% if hero.tagline %} {{ hero.tagline }}{% endif %}

{% endif %}
{%- if hero.text %}{{ hero.text }}

{% endif %}
{%- if hero.note %}{{ hero.note }}

{% endif %}
{%- for a in hero.actions or [] if a.url and a.url[:1] != "#" %}- [{{ a.title }}]({{ a.url }})
{% endfor %}
{%- set all = sections or [] %}
{%- if content and not (all | selectattr("type", "eq", "content") | list) %}{% set all = all + [{"type": "content"}] %}{% endif %}
{%- for s in all %}
{% if s.title %}## {{ s.title | one_line }}

{% endif %}
{%- if s.text %}{{ s.text }}

{% endif %}
{%- include "section-" ~ s.type ~ ".md" ignore missing %}
{% endfor %}

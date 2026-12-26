{% for c in s.items -%}
- {% if c.url and c.url[:1] != "#" %}[**{{ c.title }}**]({{ c.url }}){% else %}**{{ c.title }}**{% endif %}{% if c.label %} ({{ c.label }}){% endif %}{% if c.text %}: {{ c.text | one_line }}{% endif %}
{% endfor %}
{%- if s.after %}
{{ s.after }}
{% endif %}

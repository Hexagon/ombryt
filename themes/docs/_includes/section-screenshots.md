{% for item in s.items -%}
- {{ item.title }}: ![{{ item.image.alt }}]({{ item.image.src }})
{% endfor %}

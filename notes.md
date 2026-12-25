## TODO

Continue:
- figure out char -- glyph mapping
    - read cmap table
    - implement mappings for types 4 and 12
- render glyphs (or at least points)
    - upload them to GPU (using what? probably UBO?)

- TTF file parsing
- optimize iq's quadratic bezier SDF
- export rendered frame as png file

- this is an indented bullet point...
    - ...so VSCode knows this file is indented with 4 spaces

TTF file format reference:
https://developer.apple.com/fonts/TrueType-Reference-Manual/RM01/Chap1.html

Sebastian Lague's code:
https://github.com/SebLague/Text-Rendering/blob/main/Assets/Scripts/SebText/Loader/FontParser.cs


<!-- 
### Quadratic Bezier SDF

Consider the graph $G$ of $f(x) = x^2$ for $x \in [0, 1]$.

Let $p = (x_0, y_0) \in [0, 1]^2$.

Let $d$ be the distance from $p$ to $G$.
let $d_x$ be the distance from $p$ to $(x, f(x)) \forall x \in [0, 1]$.
$d = \min_{x \in [0, 1]} d_x = \sqrt{\min_{x \in [0, 1]} d_x^2}$.

Expand: $d_x^2 = (x_0 - x)^2 + (y_0 - x^2)^2 
       = x_0^2 - 2 x_0 x + x^2 + y_0^2 - 2 y_0 x^2 + x^4
       = x^4 + (1 - 2 y_0) x^2 - 2 x_0 x + (x_0^2 + y_0^2)$

To find the minimum, take the derivative w.r.t. $x$ and set it to zero:
$(d_x^2)' = 4 x^3 + 2 (1 - 2 y_0) x - 2 x_0 \overset ! = 0$

Simplify:
$ x^3 + \frac{(1 - 2 y_0)}{2} x - \frac {x_0} 2 = 0 $

This is a reduced cubic with $p = (1 - 2 y_0) / 2$ and $q = x_0 / 2$.

Let $\Delta = (q / 2)^2 + (p / 3)^3
= (x_0 / 4)^2 + ((1 - 2 y_0) / 6)^3
= x_0^2 / 16 + (1 - 2 y_0)^3 / 216$.

Check the sign of $\Delta$:

$\Delta > 0 \iff x_0^2 / 16 > - (1 - 2 y_0)^3 / 16
= (2 y_0 - 1)^3 / 216
\iff x_0^2 > (2 y_0 - 1)^3 \cdot 16 / 216
= (2 y_0 - 1)^3 \cdot 2 / 27
$

... -->

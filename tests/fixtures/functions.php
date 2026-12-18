<?php

function none() {}
function add($first, $second = 2 * 3,) {
    function inner($x) { return $x; }
    /* note */ return $first + $second;
}
echo add(1) ?>

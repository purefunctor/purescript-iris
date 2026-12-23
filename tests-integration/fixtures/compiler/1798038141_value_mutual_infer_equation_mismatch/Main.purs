module Main where

data Tree = Leaf | Node Tree Tree

add :: Int -> Int -> Int
add a _ = a

size Leaf = 0
size (Node l r) = add (go l) (go r)

go t = size [t]

walk t = measure [t]

measure Leaf = 0
measure (Node l r) = add (walk l) (walk r)

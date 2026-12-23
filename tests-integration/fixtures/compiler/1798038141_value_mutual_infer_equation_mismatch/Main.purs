module Main where

data Tree = Leaf | Node Tree Tree

add :: Int -> Int -> Int
add a _ = a

size Leaf = 0
size (Node l r) = add (go l) (go r)

go t = size [t]

goFirst t = sizeSecond [t]

sizeSecond Leaf = 0
sizeSecond (Node l r) = add (goFirst l) (goFirst r)

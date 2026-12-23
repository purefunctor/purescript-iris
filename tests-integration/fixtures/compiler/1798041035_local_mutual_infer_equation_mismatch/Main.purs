module Main where

data Tree = Leaf | Node Tree Tree

peerCheckedFirst unit = size
  where
  size Leaf = 0
  size "leaf" = 1
  size (Node left right) = walk left

  walk tree = size [tree]

declarationCheckedFirst unit = size
  where
  go tree = size [tree]

  size Leaf = 0
  size "leaf" = 1
  size (Node left right) = go left

variableFirst unit = size
  where
  size tree | false = 0
  size Leaf = 1
  size (Node left right) = walk left

  walk tree = size [tree]

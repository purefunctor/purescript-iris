module Main where

data Tree = Leaf | Node Tree Tree

declaredFirst unit = size
  where
  size Leaf = 0
  size "leaf" = 1
  size (Node left right) = go left

  go tree = size [tree]

usedFirst unit = size
  where
  go tree = size [tree]

  size Leaf = 0
  size "leaf" = 1
  size (Node left right) = go left

variableFirst unit = size
  where
  size tree | false = 0
  size Leaf = 1
  size (Node left right) = go left

  go tree = size [tree]

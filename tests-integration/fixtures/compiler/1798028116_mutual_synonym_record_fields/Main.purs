module Main where

data Tree a c = Leaf | Tree (Fields a c)
type Fields a c = { child :: Tree a c, value :: a }

build child value = Tree { child, value }

match tree = case tree of
  Tree fields -> fields.child
  Leaf -> Leaf

annotated :: Tree Int "phantom" -> Tree Int "phantom"
annotated tree = build (match tree) 1

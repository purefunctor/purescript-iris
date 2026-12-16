module Main where

import Iris.Unique (Key, class Unique, unique)

type Node = { key :: Key Int, other :: Int -> Key Int }

node :: Unique Int => (Int -> Key Int) -> Node
node other = { key: unique, other }

left :: Node
left = node (\_ -> right.key)

right :: Node
right = node (\_ -> left.key)

module Main where

import Prelude
import Effect (Effect)
import Effect.Console (log)

data Tree = Leaf Int | Fork Tree Tree Tree

build :: Int -> Tree
build n = if n == 0 then Leaf n else Fork (build (n - 1)) (Leaf n) (Leaf (n + 1))

update :: Tree -> Tree
update (Leaf n) = Leaf (n + 1)
update (Fork l m r) = Fork (update l) m r

total :: Tree -> Int
total (Leaf n) = n
total (Fork l m r) = total l + total m + total r

main :: Effect Unit
main = do
  log (show (total (update (build 4))))
  let old = build 5
  log (show (total (update old)))
  log (show (total old))

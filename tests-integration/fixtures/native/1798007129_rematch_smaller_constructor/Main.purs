module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Tree = Leaf Int | Pair Tree Tree | Triple Tree Tree Tree

rematch :: Tree -> Tree
rematch tree = case tree of
  Triple _ _ last -> case tree of
    Pair first _ -> Pair first last
    _ -> last
  _ -> tree

main :: Effect Unit
main = case rematch (Triple (Leaf 1) (Leaf 2) (Leaf 3)) of
  Leaf n -> log (show n)
  _ -> log "unexpected tree"

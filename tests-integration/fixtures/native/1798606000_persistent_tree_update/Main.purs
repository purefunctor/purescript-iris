module Main where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (message, try)
import Partial.Unsafe (unsafeCrashWith)

data Tree = Leaf Int | Fork Tree Tree Tree

build :: Int -> Tree
build n = if n == 0 then Leaf n else Fork (build (n - 1)) (Leaf n) (Leaf (n + 1))

update :: Int -> Tree -> Tree
update limit (Leaf n)
  | n == limit = unsafeCrashWith "leaf"
  | otherwise = Leaf (n + 1)
update limit (Fork l m r) = Fork (update limit l) m r

total :: Tree -> Int
total (Leaf n) = n
total (Fork l m r) = total l + total m + total r

attempt :: (Unit -> Tree) -> Effect Unit
attempt buildTree = do
  result <- try (pure unit >>= \u -> pure (total (update 0 (buildTree u))))
  case result of
    Left error -> log (message error)
    Right n -> log (show n)

main :: Effect Unit
main = do
  log (show (total (update 9 (build 4))))
  attempt (\_ -> build 4)
  let old = build 5
  log (show (total (update 9 old)))
  attempt (\_ -> old)
  log (show (total old))

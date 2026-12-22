module Main where

import Prelude

import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

wrap :: (Int -> Int) -> Int -> Int
wrap inner = \value -> inner (value + 1) + 1

count :: forall a. Ord a => a -> a -> Int -> Int
count low high start = go start (wrap (wrap (wrap (\value -> go (value - 1) identity))))
  where
  go remaining continue = if remaining <= 0 then continue remaining else back (remaining - 1) continue
  back remaining continue = if low < high then go remaining continue else go (remaining - 1) continue

main :: Effect Unit
main = do
  start <- Ref.new 20 >>= Ref.read
  logShow (count "a" "b" start)

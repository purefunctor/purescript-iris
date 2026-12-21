module Main where

import Prelude

import Data.Array as Array
import Data.Lazy (defer, force)
import Effect (Effect)
import Effect.Console (log)
import Effect.Ref as Ref
import Partial.Unsafe (unsafeCrashWith, unsafePartial)

head :: Partial => Array Int -> Int
head array = case Array.uncons array of
  _ | Array.length array > 0 -> 1
  _ -> unsafeCrashWith "empty"

main :: Effect Unit
main = do
  counter <- Ref.new 0
  let
    lazy = defer \_ -> 6 * 7
    expensive = defer \_ -> Array.range 1 5
  log (show (force lazy + force lazy))
  log (show (force expensive) <> show (Array.length (force expensive)))
  log ("head " <> show (unsafePartial (head [ 3 ])))
  Ref.read counter >>= show >>> log

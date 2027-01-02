-- @inline Data.Show.showIntImpl never
module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

foreign import data Buffer :: Type

foreign import emptyBuffer :: Buffer

foreign import push :: Int -> Buffer -> Buffer

foreign import total :: Buffer -> Int

foreign import pushLabelled :: String -> Buffer -> Buffer

fill :: Int -> Buffer -> Buffer
fill 0 buffer = buffer
fill n buffer = fill (n - 1) (push n buffer)

main :: Effect Unit
main = do
  let base = fill 3 (push 0 emptyBuffer)
  let extended = push 10 base
  log (show (total base))
  log (show (total extended))
  log (show (total (fill 1000 (push 0 emptyBuffer))))
  let label = show 42
  let labelled = pushLabelled label base
  log (label <> show (total labelled))

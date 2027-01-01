-- @inline Data.Show.showIntImpl never
module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

history :: Ref.Ref (Array String)
history = unsafePerformEffect (Ref.new (map show [ 1, 2, 3 ]))

nested :: Ref.Ref (Ref.Ref String)
nested = unsafePerformEffect do
  inner <- Ref.new "inner"
  Ref.new inner

main :: Effect Unit
main = do
  Ref.modify_ (_ <> [ show 4 ]) history
  Ref.read history >>= show >>> log
  inner <- Ref.read nested
  Ref.write ("updated " <> show 5) inner
  Ref.read inner >>= log
  replacement <- Ref.new ("replacement " <> show 6)
  Ref.write replacement nested
  Ref.read nested >>= Ref.read >>= log

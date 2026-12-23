module Main where

import Prelude

import Control.Monad.ST.Global (Global, toEffect)
import Data.Array ((..))
import Data.Array.ST as STArray
import Data.Array.ST.Partial as STArrayPartial
import Data.Foldable (for_)
import Effect (Effect)
import Effect.Console (log)
import Effect.Unsafe (unsafePerformEffect)
import Partial.Unsafe (unsafePartial)

history :: STArray.STArray Global String
history = unsafePerformEffect (toEffect STArray.new)

main :: Effect Unit
main = do
  for_ (1 .. 20) \index -> void (toEffect (STArray.push ("entry " <> show index) history))
  toEffect (unsafePartial (STArrayPartial.poke 0 "first" history))
  _ <- toEffect (STArray.pop history)
  snapshot <- toEffect (STArray.freeze history)
  _ <- toEffect (STArray.push "after freeze" history)
  after <- toEffect (STArray.unsafeFreeze history)
  log (show snapshot)
  log (show after)

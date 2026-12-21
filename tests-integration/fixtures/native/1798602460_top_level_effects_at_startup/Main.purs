module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

counter :: Ref.Ref Int
counter = unsafePerformEffect do
  log "counter created"
  Ref.new 0

announced :: Int
announced = unsafePerformEffect do
  log "announced initialized"
  Ref.modify (_ + 10) counter

chooseLater :: Boolean -> Int
chooseLater flag = if flag then announced else 0

main :: Effect Unit
main = do
  log "main starts"
  log (show (chooseLater true))
  Ref.modify_ (_ + 1) counter
  Ref.read counter >>= show >>> log

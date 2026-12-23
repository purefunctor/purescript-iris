module Main where

import Prelude

import Data.Array.Partial as Partial
import Effect (Effect)
import Effect.Console (logShow)
import Partial.Unsafe (unsafePartial)

hold :: (forall a. (Partial => a) -> a) -> Array Int -> Int
hold discharge array = discharge (Partial.head array) + discharge Partial.last array

relay :: (forall a. (Partial => a) -> a) -> Boolean -> (Partial => Int) -> Int
relay discharge flag value = discharge (if flag then value else 0)

discharger :: Boolean -> (forall a. (Partial => a) -> a)
discharger _ = unsafePartial

main :: Effect Unit
main = do
  logShow (hold unsafePartial [ 1, 2, 30 ])
  logShow (discharger true (Partial.tail [ 4, 5, 6 ]))
  logShow (relay (discharger true) true (Partial.head [ 7 ]))
  logShow (relay (discharger true) false (Partial.head [ 7 ]))

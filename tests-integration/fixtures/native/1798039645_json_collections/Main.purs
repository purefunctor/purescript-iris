module Main where

import Prelude

import Data.Tuple (Tuple(..))
import Effect (Effect)
import Effect.Console (log)
import Foreign.Object as Foreign
import JSON as JSON
import JSON.Array as Array
import JSON.Object as Object

main :: Effect Unit
main = do
  let items = Array.singleton JSON.null <> Array.fromArray [ JSON.fromBoolean false, JSON.fromInt 0 ] <> Array.empty
  log (show (Array.length items) <> show (map JSON.isNull (Array.toArray items)))
  log (show (map JSON.toBoolean (Array.index 1 items)) <> show (map JSON.print (Array.index (-1) items)))
  let entries = Object.fromEntries [ Tuple "a" (JSON.fromJArray items), Tuple "b" (JSON.fromString "text") ]
  let updated = Object.insert "b" (JSON.fromNumberWithDefault 7 (0.0 / 0.0)) entries
  log (show (Object.keys updated) <> show (map JSON.print (Object.lookup "b" updated)))
  log (JSON.print (JSON.fromJObject (Object.delete "b" updated)))
  log (JSON.print (JSON.fromJObject entries) <> JSON.print (JSON.fromJObject Object.empty))
  log (show (Foreign.keys (Foreign.fromFoldable (Object.entries entries))))

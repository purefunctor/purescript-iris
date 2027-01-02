-- @inline Data.Show.showIntImpl never
module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (message, name, try)
import Data.Either (Either(..))
import Partial.Unsafe (unsafeCrashWith)
import Test.Assert (assert, assert', assertEqual, assertThrows, assertThrows')

report :: String -> Effect Unit -> Effect Unit
report label action = do
  result <- try action
  log case result of
    Left error -> label <> ": " <> name error <> ": " <> message error
    Right _ -> label <> ": passed"

crash :: String -> Unit -> Array Int
crash text _ = unsafeCrashWith (text <> "!")

main :: Effect Unit
main = do
  report "assert true" (assert true)
  report "assert false" (assert false)
  report "assert' false" (assert' ("expected " <> show 1) false)
  report "assertEqual" (assertEqual { actual: [ 1, 2 ], expected: [ 1, 2 ] })
  report "assertThrows throwing" (assertThrows (crash "boom"))
  report "assertThrows returning" (assertThrows \_ -> [ 1, 2 ])
  report "assertThrows' returning" (assertThrows' "no error" \_ -> 1)
  report "assertThrows nested" (assertThrows \_ -> crash "inner" unit <> [ 3 ])

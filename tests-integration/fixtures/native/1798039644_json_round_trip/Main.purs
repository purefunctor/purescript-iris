module Main where

import Prelude

import Data.Either (Either(..))
import Data.Foldable (for_)
import Effect (Effect)
import Effect.Console (log)
import JSON as JSON

main :: Effect Unit
main = for_ inputs \input -> case JSON.parse input of
  Left _ -> log "rejected"
  Right value -> do
    log (JSON.print value)
    log (JSON.printIndented value)
  where
  inputs =
    [ " {\"b\":1,\"10\":2,\"2\":[{},false,null],\"b\":3} "
    , "[\"01234567\\nabcdefgh😀\\ud800\\u0000\",-0,0.125,5e-324,1e999,9007199254740993]"
    , "[1,]", "01", "1e+", "true false", "{\"x\":[1,{\"y\":\"abcdefgh\\u00xz\"}]}"
    ]

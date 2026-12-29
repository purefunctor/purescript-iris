module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array.ST as Array
import Effect (Effect)
import Library (ignore, step, twice)

append :: Array Int -> Array Int
append xs = ST.run do
  arr <- Array.new
  ST.foreach xs \x -> ignore (Array.push x arr)
  ignore (Array.push 3 arr)
  ignore (Array.push 7 arr)
  Array.unsafeFreeze arr

callbacks :: (Int -> Int) -> Array (Int -> Unit)
callbacks f = [ ignore f, ignore (\x -> f (x + 1)), ignore (\x -> f (x + 2)) ]

indexed :: Array Int -> Array Int
indexed xs = ST.run do
  arr <- Array.new
  ST.foreach xs \x ->
    let first = Array.push x arr
    in step first \len ->
      let action = Array.push (len * 10) arr
      in ignore action
  ignore (step (Array.push 7 arr) \len -> Array.push len arr)
  ignore (twice (Array.push 8 arr) \len -> Array.push (len + 10) arr)
  Array.unsafeFreeze arr

destructure :: Effect { left :: Int, right :: Int } -> Effect Int
destructure action = step action \{ left, right } -> pure (left - right)

messages :: Effect String -> (String -> Effect Unit) -> Effect Unit
messages action emit =
  let prefix value = "Cannot find a matching entry in the current directory: " <> value
  in step action \name -> emit (prefix name <> prefix (name <> ".js") <> prefix (name <> ".purs"))

report :: (String -> Effect String) -> (String -> Effect Unit) -> Effect Unit
report lookup emit = step (lookup "index.js") \path ->
  emit ("Cannot find a matching entry in the current directory. Run the build command first: " <> path)

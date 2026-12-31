-- @inline Data.Function.on default
-- @inline Control.Apply.applyFn.apply default
module Main where

import Prelude

import Data.Function (on)
import Inherited as Inherited

distance :: (Int -> Int) -> Int -> Int -> Int
distance project = on sub project

select :: (Int -> Int -> Int) -> (Int -> Int) -> Int -> Int
select f g = apply f g

inherited :: Int
inherited = Inherited.distance (_ + 2) 11 4 + Inherited.select (\x y -> x * 2 - y) (_ + 3) 8

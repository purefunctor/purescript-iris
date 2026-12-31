module Inherited where

import Prelude

import Data.Function (on)
import Data.HeytingAlgebra (implies)
import Data.Maybe (Maybe)

distance :: (Int -> Int) -> Int -> Int -> Int
distance project = on sub project

select :: (Int -> Int -> Int) -> (Int -> Int) -> Int -> Int
select f g = apply f g

staged :: (Unit -> Boolean) -> Boolean -> Boolean
staged f b = let h = implies (f unit) in h b

type Range = { start :: Int, end :: Int }

changed :: Boolean -> Maybe Range -> Maybe Range -> Boolean
changed enabled previous current = enabled && previous /= current

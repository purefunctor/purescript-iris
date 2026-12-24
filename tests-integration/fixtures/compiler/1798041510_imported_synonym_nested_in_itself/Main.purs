module Main where

import Library (Box(..), T, make)

value :: T (T Box) Int
value _ x = Box x

applied :: (forall a. a) -> Box Int
applied x = make x 0 "text"

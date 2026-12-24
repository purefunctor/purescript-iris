module Main where

import Library (Hidden)
import Safe.Coerce (coerce)

hidden :: Hidden
hidden = coerce 1

-- @inline Data.Show.showIntImpl never
module Opaque where

import Prelude

opaque :: String
opaque = show [ 1, 2 ]

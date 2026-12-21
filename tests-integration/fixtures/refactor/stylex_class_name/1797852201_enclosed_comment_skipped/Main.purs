module Main where

import Iris.StyleX as StyleX

styles = StyleX.create { root: { color: "red" } }

commented :: String
commented =
  ( -- The root style.
    StyleX.props styles.root
  ).className

trailing :: String
trailing = (StyleX.props styles.root {- the root -}).className

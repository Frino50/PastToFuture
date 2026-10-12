package
{
   import Game.System.GameObject.Spell.SpellIce;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4897")]
   public dynamic class spell_ice_mc extends SpellIce
   {
      
      public function spell_ice_mc()
      {
         super();
         addFrameScript(60,this.frame61);
      }
      
      internal function frame61() : *
      {
         stop();
      }
   }
}


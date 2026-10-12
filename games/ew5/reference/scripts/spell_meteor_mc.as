package
{
   import Game.System.GameObject.Spell.SpellMeteor;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5056")]
   public dynamic class spell_meteor_mc extends SpellMeteor
   {
      
      public function spell_meteor_mc()
      {
         super();
         addFrameScript(5,this.frame6,49,this.frame50);
      }
      
      internal function frame6() : *
      {
         gotoAndPlay(1);
      }
      
      internal function frame50() : *
      {
         stop();
      }
   }
}


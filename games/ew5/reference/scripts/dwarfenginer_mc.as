package
{
   import Game.System.GameObject.Character.DwarfEnginer;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1764")]
   public dynamic class dwarfenginer_mc extends DwarfEnginer
   {
      
      public function dwarfenginer_mc()
      {
         super();
         addFrameScript(14,this.frame15,26,this.frame27,85,this.frame86,103,this.frame104,118,this.frame119,133,this.frame134,160,this.frame161,207,this.frame208);
      }
      
      internal function frame15() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame27() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame86() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame104() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame119() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame134() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame161() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame208() : *
      {
         stop();
      }
   }
}


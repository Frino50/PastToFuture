package
{
   import Game.System.GameObject.Character.Cavalry;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol977")]
   public dynamic class cavalry_mc extends Cavalry
   {
      
      public function cavalry_mc()
      {
         super();
         addFrameScript(28,this.frame29,60,this.frame61,139,this.frame140,159,this.frame160,170,this.frame171,180,this.frame181,199,this.frame200,252,this.frame253);
      }
      
      internal function frame29() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame61() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame140() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame160() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame171() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame181() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame200() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame253() : *
      {
         stop();
      }
   }
}


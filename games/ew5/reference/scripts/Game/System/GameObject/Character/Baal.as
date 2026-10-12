package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Baal extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Baal()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 210)
            {
               mGF.soundMgr.playSoundEffect("voice_baal",1);
            }
            if(this.currentFrame == 169)
            {
               if(setHitTest(this,this.boxHit,5,1,"stun",2,6,2))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.strikeEffect(clip.x - 70,clip.y - 40,3,-1);
                  }
                  else
                  {
                     mGF.effectMgr.strikeEffect(clip.x + 70,clip.y - 40,3,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab3",0.7);
                  mGF.soundMgr.playSoundEffect("hit_strike4",0.7);
               }
               mGF.soundMgr.playSoundEffect("hit_explode2",1);
            }
            if(this.currentFrame == 166)
            {
               mGF.soundMgr.playSoundEffect("se_swing7",0.8);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}


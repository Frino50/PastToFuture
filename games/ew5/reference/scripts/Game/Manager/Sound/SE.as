package Game.Manager.Sound
{
   import flash.media.Sound;
   import flash.media.SoundChannel;
   import flash.media.SoundTransform;
   
   public class SE extends Sound
   {
      
      private var sndObj:Sound;
      
      private var sndChannel:SoundChannel;
      
      private var sndVolume:Number;
      
      public function SE()
      {
         super();
         this.sndObj = this;
         this.sndChannel = null;
         this.sndVolume = 1;
      }
      
      public function playSound(param1:Number = 1) : void
      {
         this.stopSound();
         this.sndChannel = this.sndObj.play();
         this.sndVolume = param1;
         this.setVolume(this.sndVolume);
      }
      
      public function stopSound() : void
      {
         if(this.sndChannel)
         {
            this.sndChannel.stop();
         }
      }
      
      public function setVolume(param1:Number) : void
      {
         var _loc2_:SoundTransform = null;
         this.sndVolume = param1;
         if(this.sndChannel)
         {
            _loc2_ = this.sndChannel.soundTransform;
            _loc2_.volume = this.sndVolume;
            this.sndChannel.soundTransform = _loc2_;
         }
      }
   }
}

